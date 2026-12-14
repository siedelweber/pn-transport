//! Exact natural counts and the retained Serde length planner.

#[cfg(feature = "serde")]
mod legacy {

    use serde_core::Serialize;
    use serde_core::ser::{
        self, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple, SerializeTupleStruct,
        SerializeTupleVariant,
    };

    use crate::frame::{Account, Frame};
    use crate::grammar::write_head_with;
    use crate::profile::{Error, ErrorKind, EventKind, Layout, Limits, Mode, Profile, Repr};

    /// A conditional size and peak-frame plan for one pure typed traversal.
    ///
    /// A plan proves neither duplicate freedom nor publication. An independently
    /// completed writer checks its actual events and may refuse a changed value.
    #[doc(hidden)]
    #[derive(Clone, Copy, Debug)]
    pub struct LengthPlan {
        output_bytes: usize,
        frame_slots: usize,
        pub(crate) plan_slots: usize,
        pub(crate) work_used: usize,
    }

    impl LengthPlan {
        /// Bytes a later successful emission writes for the same pure traversal.
        #[must_use]
        pub const fn output_bytes(&self) -> usize {
            self.output_bytes
        }
        /// Maximum simultaneous caller frame slots for that emission.
        #[must_use]
        pub const fn frame_slots(&self) -> usize {
            self.frame_slots
        }
    }

    enum PlanStorage<'a> {
        Borrowed(&'a mut [Frame]),
        #[cfg(feature = "alloc")]
        Owned(Vec<Frame>, usize),
        Counting,
    }

    impl PlanStorage<'_> {
        fn reserve_slot(&mut self, index: usize) -> Result<(), ErrorKind> {
            match self {
                Self::Borrowed(frames) => {
                    let slot = frames.get_mut(index).ok_or(ErrorKind::Scratch)?;
                    *slot = Frame::empty();
                }
                #[cfg(feature = "alloc")]
                Self::Owned(frames, limit) => {
                    if frames.len() == frames.capacity() {
                        let target = frames.capacity().saturating_mul(2).max(1).min(*limit);
                        frames
                            .try_reserve_exact(target.saturating_sub(frames.len()))
                            .map_err(|_| ErrorKind::Output)?;
                    }
                    frames.push(Frame::empty());
                }
                Self::Counting => {}
            }
            Ok(())
        }

        fn set_count(&mut self, index: usize, count: usize) {
            match self {
                Self::Borrowed(frames) => frames[index].expected = Some(count),
                #[cfg(feature = "alloc")]
                Self::Owned(frames, _) => frames[index].expected = Some(count),
                Self::Counting => {}
            }
        }
    }

    struct Counter<'a> {
        storage: PlanStorage<'a>,
        plans: usize,
        account: Account,
        profile: Profile,
        kind_pending: bool,
        bytes: usize,
        active: usize,
        peak: usize,
    }

    impl<'a> Counter<'a> {
        fn check_kind(&mut self, kind: EventKind) -> Result<(), Error> {
            if !self.profile.layout().admits(kind) {
                return Err(self.fail(ErrorKind::Shape));
            }
            if self.kind_pending {
                self.profile.validate_local(&mut self.account, None)?;
                self.kind_pending = false;
            }
            Ok(())
        }

        fn fail(&mut self, kind: ErrorKind) -> Error {
            self.account.fail(kind, None)
        }

        fn write(&mut self, amount: usize) -> Result<(), Error> {
            let next = self.bytes.checked_add(amount).ok_or_else(|| self.fail(ErrorKind::Overflow))?;
            if next > self.account.limits.bytes {
                return Err(self.fail(ErrorKind::Limit));
            }
            self.account.count(amount, None)?;
            self.bytes = next;
            Ok(())
        }

        fn head(&mut self, major: u8, argument: u64) -> Result<(), Error> {
            write_head_with(major, argument, |head| self.write(head.len()))
        }

        fn item(&mut self) -> Result<(), Error> {
            self.account.item(None)
        }

        fn open(&mut self) -> Result<(), Error> {
            self.account.enter()?;
            self.active = self.active.checked_add(1).ok_or_else(|| self.fail(ErrorKind::Overflow))?;
            self.peak = self.peak.max(self.active);
            Ok(())
        }

        fn close(&mut self, slots: usize) -> Result<(), Error> {
            self.account.leave()?;
            self.active = self.active.checked_sub(slots).ok_or_else(|| self.fail(ErrorKind::Overflow))?;
            Ok(())
        }

        fn child<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
            value.serialize(&mut *self).inspect_err(|error| {
                self.account.failure.get_or_insert(error.kind());
            })
        }

        fn child_profile<T: Serialize + ?Sized>(&mut self, value: &T, profile: Profile) -> Result<(), Error> {
            let next = self.profile.descend(profile).map_err(|kind| self.fail(kind))?;
            let old = std::mem::replace(&mut self.profile, next);
            let pending = std::mem::replace(&mut self.kind_pending, true);
            let result = self.child(value);
            self.profile = old;
            self.kind_pending = pending;
            result
        }

        fn begin<'w>(&'w mut self, major: u8, expected: Option<usize>, is_map: bool) -> Result<Compound<'w, 'a>, Error> {
            let layout = *self.profile.layout();
            self.begin_layout(major, expected, is_map, layout)
        }

        fn begin_layout<'w>(
            &'w mut self,
            major: u8,
            expected: Option<usize>,
            is_map: bool,
            layout: Layout,
        ) -> Result<Compound<'w, 'a>, Error> {
            self.item()?;
            if expected.is_none() && self.profile.mode() == Mode::Canonical {
                return Err(self.fail(ErrorKind::Shape));
            }
            let plan_index = if matches!(layout, Layout::Struct(_)) && self.profile.none_policy() == crate::NonePolicy::Omit {
                let index = self.plans;
                self.plans = self.plans.checked_add(1).ok_or_else(|| self.fail(ErrorKind::Overflow))?;
                if self.plans > self.account.limits.scratch {
                    return Err(self.fail(ErrorKind::Scratch));
                }
                self.storage.reserve_slot(index).map_err(|kind| self.fail(kind))?;
                Some(index)
            } else {
                None
            };
            self.open()?;
            Ok(Compound {
                counter: self,
                major,
                expected,
                is_map,
                seen: 0,
                source_seen: 0,
                pending: false,
                omitted: false,
                key_slots: 0,
                layout,
                plan_index,
                outer: 0,
            })
        }

        fn variant_layout(&mut self, index: u32, name: &'static str) -> Result<Option<&'static Layout>, Error> {
            if let Layout::Enum(variants) = self.profile.layout() {
                for variant in *variants {
                    self.account.count(1, None)?;
                    if variant.index() == index && variant.serde_name() == name {
                        return Ok(Some(variant.payload()));
                    }
                }
                Err(self.fail(ErrorKind::Shape))
            } else {
                Ok(None)
            }
        }

        fn finish(&mut self) -> Result<LengthPlan, Error> {
            if let Some(kind) = self.account.failure {
                return Err(Error::new(kind, None));
            }
            if self.account.roots != 1 || self.account.open != 0 || !self.account.counts_agree {
                return Err(self.fail(ErrorKind::Shape));
            }
            let frame_slots = self
                .plans
                .checked_add(self.peak)
                .ok_or_else(|| self.fail(ErrorKind::Overflow))?;
            if frame_slots > self.account.limits.scratch {
                return Err(self.fail(ErrorKind::Scratch));
            }
            Ok(LengthPlan {
                output_bytes: self.bytes,
                frame_slots,
                plan_slots: self.plans,
                work_used: self.account.work,
            })
        }
    }

    /// Count a typed traversal into caller-owned plan slots, without publishing bytes.
    fn count_with<T: Serialize + ?Sized>(
        value: &T,
        profile: Profile,
        storage: PlanStorage<'_>,
        limits: Limits,
    ) -> Result<LengthPlan, Error> {
        let mut counter = Counter {
            storage,
            plans: 0,
            account: Account::new(limits),
            profile,
            kind_pending: true,
            bytes: 0,
            active: 0,
            peak: 0,
        };
        let result = value.serialize(&mut counter);
        if let Some(kind) = counter.account.failure {
            return Err(Error::new(kind, None));
        }
        result?;
        counter.finish()
    }

    /// Count with caller-owned plan slots.
    pub(crate) fn count<T: Serialize + ?Sized>(
        value: &T,
        profile: Profile,
        frames: &mut [Frame],
        limits: Limits,
    ) -> Result<LengthPlan, Error> {
        count_with(value, profile, PlanStorage::Borrowed(frames), limits)
    }

    /// Count with fallible, bounded internal plan storage.
    pub(crate) fn length<T: Serialize + ?Sized>(value: &T, profile: Profile, limits: Limits) -> Result<LengthPlan, Error> {
        count_with(value, profile, PlanStorage::Counting, limits)
    }

    /// Count and retain the recorded member counts for an allocating writer.
    #[cfg(feature = "alloc")]
    pub(crate) fn owned<T: Serialize + ?Sized>(
        value: &T,
        profile: Profile,
        limits: Limits,
    ) -> Result<(LengthPlan, Vec<Frame>), Error> {
        let mut counter = Counter {
            storage: PlanStorage::Owned(Vec::new(), limits.scratch),
            plans: 0,
            account: Account::new(limits),
            profile,
            kind_pending: true,
            bytes: 0,
            active: 0,
            peak: 0,
        };
        let result = value.serialize(&mut counter);
        if let Some(kind) = counter.account.failure {
            return Err(Error::new(kind, None));
        }
        result?;
        let plan = counter.finish()?;
        // This counter was constructed with Owned storage, and no method replaces its storage kind.
        // Justified: the counter's owned storage kind cannot change after construction.
        #[expect(clippy::unreachable, reason = "the owned counter keeps its owned storage kind")]
        let PlanStorage::Owned(frames, _) = counter.storage else {
            unreachable!("owned plan storage changed kind")
        };
        Ok((plan, frames))
    }

    struct Compound<'w, 'a> {
        counter: &'w mut Counter<'a>,
        major: u8,
        expected: Option<usize>,
        is_map: bool,
        seen: usize,
        source_seen: usize,
        pending: bool,
        omitted: bool,
        key_slots: usize,
        layout: Layout,
        plan_index: Option<usize>,
        outer: usize,
    }

    struct CountOptional<'c, 'w, 'a> {
        compound: &'c mut Compound<'w, 'a>,
        key: crate::Key,
        child: crate::ChildProfile,
    }

    impl crate::option_event::OptionalMember for CountOptional<'_, '_, '_> {
        fn none(&mut self) -> Result<(), Error> {
            self.compound.omitted = true;
            self.compound.source_seen = self
                .compound
                .source_seen
                .checked_add(1)
                .ok_or_else(|| self.compound.counter.fail(ErrorKind::Overflow))?;
            Ok(())
        }

        fn some<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
            if !self.compound.is_map && self.compound.omitted {
                return Err(self.compound.counter.fail(ErrorKind::Shape));
            }
            if self.compound.is_map {
                self.compound.key(&self.key)?;
            }
            self.compound.counter.child_profile(value, (self.child)())?;
            self.compound.pending = false;
            self.compound.increment()?;
            self.compound.source_seen = self
                .compound
                .source_seen
                .checked_add(1)
                .ok_or_else(|| self.compound.counter.fail(ErrorKind::Overflow))?;
            Ok(())
        }
    }

    impl Compound<'_, '_> {
        fn increment(&mut self) -> Result<(), Error> {
            self.seen = self
                .seen
                .checked_add(1)
                .ok_or_else(|| self.counter.fail(ErrorKind::Overflow))?;
            Ok(())
        }

        fn element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
            let at = if matches!(self.layout, Layout::Struct(_)) {
                self.source_seen
            } else {
                self.seen
            };
            let child = match self.layout {
                Layout::Sequence(child) => Some(child()),
                Layout::Tuple(children) => Some(children.get(at).ok_or_else(|| self.counter.fail(ErrorKind::Shape))?()),
                Layout::Struct(members) => Some(members.get(at).ok_or_else(|| self.counter.fail(ErrorKind::Shape))?.child()()),
                Layout::Option(child) if at == 1 => Some(child()),
                Layout::Option(_) | Layout::Dynamic => None,
                _ => return Err(self.counter.fail(ErrorKind::Shape)),
            };
            // The option marker and declared variant index are internal scalar words, not
            // events sent by the profiled value.
            let marker = at == 0
                && (matches!(self.layout, Layout::Option(_))
                    || (matches!(self.layout, Layout::Dynamic) && matches!(self.counter.profile.layout(), Layout::Enum(_))));
            if marker {
                self.counter.child_profile(value, Profile::inherited(&Layout::Scalar))?;
            } else if let Some(child) = child {
                self.counter.child_profile(value, child)?;
            } else {
                self.counter.child(value)?;
            }
            self.increment()
        }

        fn key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
            if self.pending {
                return Err(self.counter.fail(ErrorKind::Shape));
            }
            if let Layout::Map { key: child, .. } = self.layout {
                self.counter.child_profile(key, child())?;
            } else if matches!(self.layout, Layout::Struct(_)) {
                // A declared member key is an internal scalar, not a struct event.
                self.counter.child_profile(key, Profile::inherited(&Layout::Scalar))?;
            } else {
                self.counter.child(key)?;
            }
            if self.counter.profile.mode() == Mode::General {
                self.counter.active = self
                    .counter
                    .active
                    .checked_add(1)
                    .ok_or_else(|| self.counter.fail(ErrorKind::Overflow))?;
                self.key_slots = self
                    .key_slots
                    .checked_add(1)
                    .ok_or_else(|| self.counter.fail(ErrorKind::Overflow))?;
                self.counter.peak = self.counter.peak.max(self.counter.active);
            }
            self.pending = true;
            Ok(())
        }

        fn value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
            if !self.pending {
                return Err(self.counter.fail(ErrorKind::Shape));
            }
            match self.layout {
                Layout::Map { value: child, .. } => self.counter.child_profile(value, child())?,
                Layout::Struct(members) => {
                    let member = members
                        .get(self.source_seen)
                        .ok_or_else(|| self.counter.fail(ErrorKind::Shape))?;
                    self.counter.child_profile(value, member.child()())?;
                }
                _ => self.counter.child(value)?,
            }
            self.pending = false;
            self.increment()
        }

        fn field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
            if let Layout::Struct(members) = self.layout {
                let member = members
                    .get(self.source_seen)
                    .ok_or_else(|| self.counter.fail(ErrorKind::Shape))?;
                if member.serde_name() != name {
                    return Err(self.counter.fail(ErrorKind::Shape));
                }
                if self.counter.profile.none_policy() == crate::NonePolicy::Omit
                    && let Layout::Option(inner) = member.child()().layout()
                {
                    let mut event = CountOptional {
                        compound: self,
                        key: member.key(),
                        child: *inner,
                    };
                    return value.serialize(crate::option_event::Event(&mut event));
                }
                if !self.is_map && self.omitted {
                    return Err(self.counter.fail(ErrorKind::Shape));
                }
                if self.is_map {
                    self.key(&member.key())?;
                    self.value(value)?;
                } else {
                    self.element(value)?;
                }
                self.source_seen = self
                    .source_seen
                    .checked_add(1)
                    .ok_or_else(|| self.counter.fail(ErrorKind::Overflow))?;
                Ok(())
            } else if self.is_map {
                self.key(name)?;
                self.value(value)
            } else {
                self.element(value)
            }
        }

        fn end(self) -> Result<(), Error> {
            if self.pending {
                return Err(self.counter.fail(ErrorKind::Shape));
            }
            if let Layout::Struct(members) = self.layout {
                if self.source_seen != members.len() || self.expected != Some(members.len()) {
                    return Err(self.counter.fail(ErrorKind::Shape));
                }
            } else if self.expected.is_some_and(|expected| expected != self.seen) {
                return Err(self.counter.fail(ErrorKind::Shape));
            }
            if let Some(index) = self.plan_index {
                self.counter.storage.set_count(index, self.seen);
            }
            if let Some(count) = self.expected {
                let output_count = if self.plan_index.is_some() { self.seen } else { count };
                let output_count = u64::try_from(output_count).map_err(|_| self.counter.fail(ErrorKind::Overflow))?;
                self.counter.head(self.major, output_count)?;
            } else {
                self.counter.write(2)?;
            }
            self.counter.close(1 + self.key_slots)?;
            if self.outer != 0 {
                self.counter.close(self.outer)?;
            }
            Ok(())
        }
    }

    impl SerializeSeq for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> {
            self.element(v)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }
    impl SerializeTuple for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> {
            self.element(v)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }
    impl SerializeTupleStruct for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> {
            self.element(v)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }
    impl SerializeTupleVariant for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_field<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Error> {
            self.element(v)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }
    impl SerializeMap for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
            self.key(key)
        }
        fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
            self.value(value)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }
    impl SerializeStruct for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
            self.field(name, value)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }
    impl SerializeStructVariant for Compound<'_, '_> {
        type Ok = ();
        type Error = Error;
        fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), Error> {
            self.field(name, value)
        }
        fn end(self) -> Result<(), Error> {
            self.end()
        }
    }

    impl<'a, 'w> ser::Serializer for &'w mut Counter<'a> {
        type Ok = ();
        type Error = Error;
        type SerializeSeq = Compound<'w, 'a>;
        type SerializeTuple = Compound<'w, 'a>;
        type SerializeTupleStruct = Compound<'w, 'a>;
        type SerializeTupleVariant = Compound<'w, 'a>;
        type SerializeMap = Compound<'w, 'a>;
        type SerializeStruct = Compound<'w, 'a>;
        type SerializeStructVariant = Compound<'w, 'a>;

        fn serialize_bool(self, _: bool) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.item()?;
            self.write(1)
        }
        fn serialize_u8(self, v: u8) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_u64(u64::from(v))
        }
        fn serialize_u16(self, v: u16) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_u64(u64::from(v))
        }
        fn serialize_u32(self, v: u32) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_u64(u64::from(v))
        }
        fn serialize_u64(self, v: u64) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.item()?;
            self.head(0, v)
        }
        fn serialize_u128(self, v: u128) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            let value = u64::try_from(v).map_err(|_| self.fail(ErrorKind::Unsupported))?;
            self.serialize_u64(value)
        }
        fn serialize_i8(self, v: i8) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_i64(i64::from(v))
        }
        fn serialize_i16(self, v: i16) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_i64(i64::from(v))
        }
        fn serialize_i32(self, v: i32) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_i64(i64::from(v))
        }
        fn serialize_i64(self, v: i64) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            if self.profile.mode() == Mode::Canonical {
                return Err(self.fail(ErrorKind::Unsupported));
            }
            self.item()?;
            if v >= 0 {
                self.head(0, v.unsigned_abs())
            } else {
                self.head(1, v.unsigned_abs() - 1)
            }
        }
        fn serialize_i128(self, v: i128) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            let value = i64::try_from(v).map_err(|_| self.fail(ErrorKind::Unsupported))?;
            self.serialize_i64(value)
        }
        fn serialize_f32(self, v: f32) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.serialize_f64(f64::from(v))
        }
        fn serialize_f64(self, v: f64) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            if self.profile.mode() == Mode::Canonical {
                return Err(self.fail(ErrorKind::Unsupported));
            }
            let reduced = crate::scalar::reduce_f64(v).ok_or_else(|| self.fail(ErrorKind::Unsupported))?;
            self.item()?;
            match reduced {
                crate::scalar::ReducedFloat::Half(_) => self.write(3),
                crate::scalar::ReducedFloat::Single(_) => self.write(5),
                crate::scalar::ReducedFloat::Double(_) => self.write(9),
            }
        }
        fn serialize_char(self, _: char) -> Result<(), Error> {
            Err(self.fail(ErrorKind::Unsupported))
        }
        fn serialize_str(self, v: &str) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.item()?;
            let count = u64::try_from(v.len()).map_err(|_| self.fail(ErrorKind::Overflow))?;
            self.head(3, count)?;
            self.write(v.len())
        }
        fn serialize_bytes(self, v: &[u8]) -> Result<(), Error> {
            self.check_kind(EventKind::Scalar)?;
            self.item()?;
            let count = u64::try_from(v.len()).map_err(|_| self.fail(ErrorKind::Overflow))?;
            self.head(2, count)?;
            self.write(v.len())
        }
        fn serialize_none(self) -> Result<(), Error> {
            self.check_kind(EventKind::Option)?;
            let mut compound = self.begin(4, Some(1), false)?;
            compound.element(&0u8)?;
            compound.end()
        }
        fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Error> {
            self.check_kind(EventKind::Option)?;
            let mut compound = self.begin(4, Some(2), false)?;
            compound.element(&1u8)?;
            compound.element(value)?;
            compound.end()
        }
        fn serialize_unit(self) -> Result<(), Error> {
            self.check_kind(EventKind::Unit)?;
            self.item()?;
            self.write(1)
        }
        fn serialize_unit_struct(self, _: &'static str) -> Result<(), Error> {
            self.check_kind(EventKind::Unit)?;
            self.serialize_unit()
        }
        fn serialize_unit_variant(self, _: &'static str, index: u32, name: &'static str) -> Result<(), Error> {
            self.check_kind(EventKind::UnitVariant)?;
            if self
                .variant_layout(index, name)?
                .is_some_and(|layout| !matches!(layout, Layout::Unit))
            {
                return Err(self.fail(ErrorKind::Shape));
            }
            let mut compound = self.begin(4, Some(1), false)?;
            compound.layout = Layout::Dynamic;
            compound.element(&index)?;
            compound.end()
        }
        fn serialize_newtype_struct<T: Serialize + ?Sized>(self, name: &'static str, value: &T) -> Result<(), Error> {
            self.check_kind(if name == crate::reference::REFERENCE_NAME {
                EventKind::Reference
            } else {
                EventKind::Newtype
            })?;
            if name == crate::reference::REFERENCE_NAME {
                self.item()?;
                self.head(2, 32)?;
                return self.write(32);
            }
            if let Layout::Newtype(child) = self.profile.layout() {
                self.child_profile(value, child())
            } else {
                self.child(value)
            }
        }
        fn serialize_newtype_variant<T: Serialize + ?Sized>(
            self,
            _: &'static str,
            index: u32,
            name: &'static str,
            value: &T,
        ) -> Result<(), Error> {
            self.check_kind(EventKind::NewtypeVariant)?;
            let payload = self.variant_layout(index, name)?;
            if payload.is_some_and(|layout| !matches!(layout, Layout::Newtype(_))) {
                return Err(self.fail(ErrorKind::Shape));
            }
            let mut compound = self.begin(4, Some(2), false)?;
            compound.layout = Layout::Dynamic;
            compound.element(&index)?;
            if let Some(Layout::Newtype(child)) = payload {
                compound.counter.child_profile(value, child())?;
                compound.increment()?;
            } else {
                compound.element(value)?;
            }
            compound.end()
        }
        fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Error> {
            self.check_kind(EventKind::Sequence)?;
            self.begin(4, len, false)
        }
        fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Error> {
            self.check_kind(EventKind::Tuple)?;
            self.begin(4, Some(len), false)
        }
        fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<Self::SerializeTupleStruct, Error> {
            self.check_kind(EventKind::TupleStruct)?;
            self.begin(4, Some(len), false)
        }
        fn serialize_tuple_variant(
            self,
            _: &'static str,
            index: u32,
            name: &'static str,
            len: usize,
        ) -> Result<Self::SerializeTupleVariant, Error> {
            self.check_kind(EventKind::TupleVariant)?;
            let payload = self.variant_layout(index, name)?;
            if payload.is_some_and(|layout| !matches!(layout, Layout::Tuple(_))) {
                return Err(self.fail(ErrorKind::Shape));
            }
            self.item()?;
            self.open()?;
            self.head(4, 2)?;
            self.child_profile(&index, Profile::inherited(&Layout::Scalar))?;
            let inner_layout = payload.copied().unwrap_or(Layout::Dynamic);
            let mut inner = self.begin_layout(4, Some(len), false, inner_layout)?;
            inner.outer = 1;
            Ok(inner)
        }
        fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Error> {
            self.check_kind(EventKind::Map)?;
            self.begin(5, len, true)
        }
        fn serialize_struct(self, _: &'static str, len: usize) -> Result<Self::SerializeStruct, Error> {
            self.check_kind(EventKind::Struct)?;
            if self.profile.repr() == Repr::Map {
                self.begin(5, Some(len), true)
            } else {
                self.begin(4, Some(len), false)
            }
        }
        fn serialize_struct_variant(
            self,
            _: &'static str,
            index: u32,
            name: &'static str,
            len: usize,
        ) -> Result<Self::SerializeStructVariant, Error> {
            self.check_kind(EventKind::StructVariant)?;
            let payload = self.variant_layout(index, name)?;
            if payload.is_some_and(|layout| !matches!(layout, Layout::Struct(_))) {
                return Err(self.fail(ErrorKind::Shape));
            }
            self.item()?;
            self.open()?;
            self.head(4, 2)?;
            self.child_profile(&index, Profile::inherited(&Layout::Scalar))?;
            let inner_layout = payload.copied().unwrap_or(Layout::Dynamic);
            let mut inner = self.begin_layout(4, Some(len), false, inner_layout)?;
            inner.outer = 1;
            Ok(inner)
        }
        fn collect_str<T: std::fmt::Display + ?Sized>(self, _: &T) -> Result<(), Error> {
            Err(self.fail(ErrorKind::Unsupported))
        }
    }
}

#[cfg(feature = "serde")]
pub use legacy::LengthPlan;
#[cfg(all(feature = "serde", feature = "alloc"))]
pub(crate) use legacy::owned;
#[cfg(feature = "serde")]
pub(crate) use legacy::{count, length};

use std::cmp::Ordering;

/// A returned failure to back an exact count or its copy.
#[derive(Debug, PartialEq, Eq)]
pub struct HostResourceFailure {
    /// Preparation phase.
    pub phase: &'static str,
    /// Exact requested capacity, when already retained.
    pub requested: Option<Count>,
}

/// An exact natural with four physical inline limbs.
#[derive(Debug, Eq)]
pub struct Count {
    inline: [u32; 4],
    wide: Vec<u32>,
    len: usize,
}

/// A malformed minimal unsigned magnitude or failed host backing.
#[derive(Debug, PartialEq, Eq)]
pub enum CountInputFailure {
    /// There are no magnitude bytes.
    Empty,
    /// A multi-byte magnitude has a leading zero.
    Nonminimal,
    /// The host could not back the count.
    HostResourceFailure(HostResourceFailure),
}

impl PartialEq for Count {
    fn eq(&self, other: &Self) -> bool {
        self.cmp_exact(other) == Ordering::Equal
    }
}

#[deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]
impl Count {
    /// Construct zero without allocation.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            inline: [0; 4],
            wide: Vec::new(),
            len: 1,
        }
    }

    /// Construct a machine `u64` without allocation.
    // Justified: The two base-2^32 limbs deliberately extract the low and high halves of one u64.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The low and high base-2^32 limbs deliberately split this u64."
    )]
    #[must_use]
    pub const fn from_u64(value: u64) -> Self {
        Self {
            inline: [value as u32, (value >> 32) as u32, 0, 0],
            wide: Vec::new(),
            len: if value > u32::MAX as u64 { 2 } else { 1 },
        }
    }

    /// The normalized logical width. Zero occupies one limb.
    #[must_use]
    pub(crate) fn logical_width(&self) -> usize {
        self.len
    }

    /// Convert a checked magnitude for addressing an already backed host slice.
    /// This conversion never selects an accounting operand.
    #[must_use]
    #[cfg(any(feature = "value", test))]
    pub(crate) fn backed_offset(&self) -> Option<usize> {
        if self.len > 2 {
            return None;
        }
        let low = u64::from(self.limbs().first().copied()?);
        let high = u64::from(self.limbs().get(1).copied().unwrap_or(0));
        usize::try_from(low | (high << 32)).ok()
    }

    fn limbs(&self) -> &[u32] {
        if self.wide.is_empty() {
            self.inline.get(..self.len).unwrap_or_default()
        } else {
            self.wide.get(..self.len).unwrap_or_default()
        }
    }

    fn host(phase: &'static str) -> HostResourceFailure {
        HostResourceFailure { phase, requested: None }
    }

    fn allocated(len: usize, phase: &'static str) -> Result<Self, HostResourceFailure> {
        let mut out = Self::zero();
        out.len = len;
        if len > 4 {
            out.wide.try_reserve_exact(len).map_err(|_| Self::host(phase))?;
            out.wide.resize(len, 0);
        }
        Ok(out)
    }

    fn limbs_mut(&mut self) -> &mut [u32] {
        if self.wide.is_empty() {
            self.inline.get_mut(..self.len).unwrap_or_default()
        } else {
            self.wide.get_mut(..self.len).unwrap_or_default()
        }
    }

    fn normalize(&mut self) {
        while self.len > 1 && self.limbs().last().is_some_and(|limb| *limb == 0) {
            self.len = self.len.saturating_sub(1);
        }
        if self.len <= 4 && !self.wide.is_empty() {
            // Inline limbs above the new width still hold the value from before widening; clear them
            // so a later in-place addition that extends the width reads zeros there.
            let len = self.len;
            self.inline = [0; 4];
            for (destination, value) in self.inline.iter_mut().zip(self.wide.iter().take(len)) {
                *destination = *value;
            }
            self.wide = Vec::new();
        } else if !self.wide.is_empty() {
            self.wide.truncate(self.len);
        }
    }

    /// Parse only nonempty minimal unsigned big-endian bytes.
    ///
    /// # Errors
    /// Returns malformed input for empty or leading-zero encodings, and host failure for wide backing.
    pub fn from_be_bytes(bytes: &[u8]) -> Result<Self, CountInputFailure> {
        if bytes.is_empty() {
            return Err(CountInputFailure::Empty);
        }
        if bytes.len() > 1 && bytes.first() == Some(&0) {
            return Err(CountInputFailure::Nonminimal);
        }
        let len = bytes.len().div_ceil(4);
        let mut out = Self::allocated(len, "count.parse").map_err(CountInputFailure::HostResourceFailure)?;
        for (limb, chunk) in out.limbs_mut().iter_mut().zip(bytes.rchunks(4)) {
            *limb = chunk.iter().fold(0, |value, byte| (value << 8) | u32::from(*byte));
        }
        out.normalize();
        Ok(out)
    }

    /// Compare exact magnitudes, independent of physical capacity.
    #[must_use]
    pub fn cmp_exact(&self, other: &Self) -> Ordering {
        self.len
            .cmp(&other.len)
            .then_with(|| self.limbs().iter().rev().cmp(other.limbs().iter().rev()))
    }

    /// Copy the magnitude with fallible wide backing.
    ///
    /// # Errors
    /// Returns host failure when a wide copy cannot be backed.
    pub fn try_clone(&self) -> Result<Self, HostResourceFailure> {
        let mut out = Self::allocated(self.len, "count.copy")?;
        out.limbs_mut().copy_from_slice(self.limbs());
        Ok(out)
    }

    /// Add exact magnitudes with fallible carry backing.
    ///
    /// # Errors
    /// Returns host failure when a wide result cannot be backed.
    // Justified: Each sum keeps its low base-2^32 limb and propagates the recorded carry.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Each sum is split into its low limb and separate carry."
    )]
    pub fn try_add(&self, other: &Self) -> Result<Self, HostResourceFailure> {
        let max_len = self.len.max(other.len);
        let len = max_len.checked_add(1).ok_or_else(|| Self::host("count.add"))?;
        let mut out = Self::allocated(len, "count.add")?;
        let mut carry = 0u64;
        // The result has one limb above both operands; that limb receives the final carry.
        for (i, slot) in out.limbs_mut().iter_mut().enumerate() {
            let a = self.limbs().get(i).copied().unwrap_or(0);
            let b = other.limbs().get(i).copied().unwrap_or(0);
            // Justified: two base-2^32 limbs and a carry of at most one sum below 2^33.
            #[expect(clippy::arithmetic_side_effects, reason = "two limbs and a carry of at most one fit in u64")]
            let sum = u64::from(a) + u64::from(b) + carry;
            *slot = sum as u32;
            carry = sum >> 32;
        }
        out.normalize();
        Ok(out)
    }

    /// Multiply exact magnitudes using schoolbook limb products.
    ///
    /// # Errors
    /// Returns host failure when a wide product cannot be backed.
    // Justified: Each product column keeps its low base-2^32 limb and propagates the recorded carry.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Each product column is split into its low limb and separate carry."
    )]
    pub fn try_mul(&self, other: &Self) -> Result<Self, HostResourceFailure> {
        let len = self.len.checked_add(other.len).ok_or_else(|| Self::host("count.mul"))?;
        let mut out = Self::allocated(len, "count.mul")?;
        for (i, a) in self.limbs().iter().enumerate() {
            let mut carry = 0u64;
            // Row i occupies result limbs i..i + other.len and stores its carry in the next limb;
            // the result has self.len + other.len limbs, so both always exist.
            let mut columns = out.limbs_mut().iter_mut().skip(i);
            for (b, slot) in other.limbs().iter().zip(&mut columns) {
                // Justified: (2^32-1)^2 plus a limb and a carry, each below 2^32, is at most 2^64-1.
                #[expect(
                    clippy::arithmetic_side_effects,
                    reason = "a limb product plus a limb and a carry fits in u64"
                )]
                let product = u64::from(*a) * u64::from(*b) + u64::from(*slot) + carry;
                *slot = product as u32;
                carry = product >> 32;
            }
            if let Some(slot) = columns.next() {
                *slot = carry as u32;
            }
        }
        out.normalize();
        Ok(out)
    }

    /// Subtract a previously known held quantity.
    // Justified: The low base-2^32 limb is retained while its borrow is propagated separately.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Subtraction keeps one base-2^32 limb after recording its borrow."
    )]
    pub(crate) fn try_sub_known(&self, other: &Self) -> Result<Self, HostResourceFailure> {
        if self.cmp_exact(other) == Ordering::Less {
            return Err(Self::host("count.sub"));
        }
        let mut out = Self::allocated(self.len, "count.sub")?;
        let mut borrow = 0u64;
        for (i, (slot, left)) in out.limbs_mut().iter_mut().zip(self.limbs()).enumerate() {
            let a = u64::from(*left);
            // Justified: one base-2^32 limb plus a borrow of at most one is below 2^33.
            #[expect(clippy::arithmetic_side_effects, reason = "a limb and a borrow of at most one fit in u64")]
            let b = u64::from(other.limbs().get(i).copied().unwrap_or(0)) + borrow;
            *slot = a.wrapping_sub(b) as u32;
            borrow = u64::from(a < b);
        }
        out.normalize();
        Ok(out)
    }

    /// Prepare physical counter backing for a logically determined upper width.
    /// Spare host capacity never changes that upper width or its charge.
    pub(crate) fn prepare_width(&mut self, required: usize) -> Result<(), HostResourceFailure> {
        if required <= 4 {
            return Ok(());
        }
        if self.wide.is_empty() {
            let mut backing = Vec::new();
            backing.try_reserve_exact(required).map_err(|_| Self::host("count.backing"))?;
            backing.extend_from_slice(self.inline.get(..self.len).unwrap_or_default());
            self.wide = backing;
        } else if self.wide.capacity() < required {
            self.wide
                .try_reserve_exact(required.saturating_sub(self.wide.len()))
                .map_err(|_| Self::host("count.backing"))?;
        }
        Ok(())
    }

    /// Add into an already prepared counter without another host request.
    // Justified: A prepared counter retains the low limb while carrying into its next limb.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The low limb is retained while carry is stored in the next limb."
    )]
    pub(crate) fn add_prepared(&mut self, rhs: &Self) -> Result<(), HostResourceFailure> {
        let old_len = self.len;
        let max_len = old_len.max(rhs.len);
        let capacity = max_len.checked_add(1).ok_or_else(|| Self::host("count.add"))?;
        if !self.wide.is_empty() {
            if self.wide.capacity() < capacity {
                return Err(Self::host("count.backing"));
            }
            self.wide.resize(capacity, 0);
        } else if capacity > 4 {
            return Err(Self::host("count.backing"));
        }
        self.len = capacity;
        let mut carry = 0u64;
        for index in 0..max_len {
            let left = self.limbs().get(index).copied().unwrap_or(0);
            let right = rhs.limbs().get(index).copied().unwrap_or(0);
            // Justified: two base-2^32 limbs and a carry of at most one sum below 2^33.
            #[expect(clippy::arithmetic_side_effects, reason = "two limbs and a carry of at most one fit in u64")]
            let sum = u64::from(left) + u64::from(right) + carry;
            let Some(slot) = self.limbs_mut().get_mut(index) else {
                return Err(Self::host("count.add"));
            };
            *slot = sum as u32;
            carry = sum >> 32;
        }
        let Some(slot) = self.limbs_mut().get_mut(max_len) else {
            return Err(Self::host("count.add"));
        };
        *slot = carry as u32;
        self.normalize();
        Ok(())
    }

    /// Replace a counter from already prepared backing without a host request.
    pub(crate) fn assign_prepared(&mut self, source: &Self) {
        if self.wide.is_empty() {
            self.inline.fill(0);
            for (destination, value) in self.inline.iter_mut().zip(source.limbs()) {
                *destination = *value;
            }
        } else {
            self.wide.clear();
            self.wide.extend_from_slice(source.limbs());
        }
        self.len = source.len;
    }

    /// Add to a counter whose upper width was prepared before physical acquisition.
    // Justified: each sum keeps one base-2^32 limb and propagates the carry.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The low limb is retained while carry is propagated separately."
    )]
    pub(crate) fn add_acquired(&mut self, rhs: &Self) {
        let old_len = self.len;
        let max_len = self.len.max(rhs.len);
        let target_len = max_len.saturating_add(1);
        if !self.wide.is_empty() {
            self.wide.resize(target_len, 0);
        }
        self.len = target_len;
        let mut carry = 0u64;
        for (index, slot) in self.limbs_mut().iter_mut().take(max_len).enumerate() {
            let right = rhs.limbs().get(index).copied().unwrap_or(0);
            let left = if index < old_len { *slot } else { 0 };
            // Justified: two base-2^32 limbs and a carry of at most one sum below 2^33.
            #[expect(clippy::arithmetic_side_effects, reason = "two limbs and a carry of at most one fit in u64")]
            let sum = u64::from(left) + u64::from(right) + carry;
            *slot = sum as u32;
            carry = sum >> 32;
        }
        if let Some(slot) = self.limbs_mut().get_mut(max_len) {
            *slot = carry as u32;
        }
        self.normalize();
    }

    /// Return false only if a purported held-credit relation is invalid.
    // Justified: The low base-2^32 limb is retained while its borrow is propagated separately.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "The low limb is retained while borrow is propagated separately."
    )]
    pub(crate) fn sub_assign_known(&mut self, rhs: &Self) -> bool {
        if self.cmp_exact(rhs) == Ordering::Less {
            return false;
        }
        let mut borrow = 0u64;
        for index in 0..self.len {
            let left = u64::from(self.limbs().get(index).copied().unwrap_or(0));
            // Justified: one base-2^32 limb plus a borrow of at most one is below 2^33.
            #[expect(clippy::arithmetic_side_effects, reason = "a limb and a borrow of at most one fit in u64")]
            let right = u64::from(rhs.limbs().get(index).copied().unwrap_or(0)) + borrow;
            let Some(slot) = self.limbs_mut().get_mut(index) else {
                return false;
            };
            *slot = left.wrapping_sub(right) as u32;
            borrow = u64::from(left < right);
        }
        self.normalize();
        true
    }

    /// Write one minimal unsigned big-endian magnitude with prepaid report authority.
    ///
    /// # Errors
    /// Returns the account's report stop when prepaid authority or host output backing fails.
    pub fn write_minimal_be<'a>(
        &self,
        out: &mut Vec<u8>,
        permit: &mut crate::account::ReportPermit<'_, 'a>,
    ) -> Result<(), crate::account::Stop<'a>> {
        let high = self.limbs().last().copied().unwrap_or(0);
        let high_bytes = if high == 0 {
            1
        } else {
            4usize.saturating_sub((high.leading_zeros() / 8) as usize)
        };
        let Some(len) = self
            .len
            .saturating_sub(1)
            .checked_mul(4)
            .and_then(|value| value.checked_add(high_bytes))
        else {
            return Err(permit.fail(crate::account::OperationFailure::HostResourceFailure(Self::host(
                "report.count",
            ))));
        };
        permit.claim_octets(len)?;
        if out.try_reserve_exact(len).is_err() {
            return Err(permit.fail(crate::account::OperationFailure::HostResourceFailure(Self::host(
                "report.count",
            ))));
        }
        let mut first = true;
        for limb in self.limbs().iter().rev() {
            let bytes = limb.to_be_bytes();
            let skip = if first { 4usize.saturating_sub(high_bytes) } else { 0 };
            out.extend_from_slice(bytes.get(skip..).unwrap_or_default());
            first = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod natural_tests {
    use super::{Count, CountInputFailure};
    use std::cmp::Ordering;

    fn ok<T, E>(result: Result<T, E>) -> Result<T, &'static str> {
        result.map_err(|_| "unexpected count failure")
    }

    /// ´test:unit:minimal-bytes-and-four-inline-words´
    #[test]
    fn minimal_bytes_and_four_inline_words() -> Result<(), &'static str> {
        assert_eq!(Count::from_be_bytes(&[]), Err(CountInputFailure::Empty));
        assert_eq!(Count::from_be_bytes(&[0, 1]), Err(CountInputFailure::Nonminimal));
        let wide = ok(Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))?;
        assert_eq!(wide.logical_width(), 4);
        assert_eq!(wide.cmp_exact(&Count::from_u64(u64::MAX)), Ordering::Greater);
        Ok(())
    }

    /// ´test:unit:exact-arithmetic-crosses-machine-width´
    #[test]
    fn exact_arithmetic_crosses_machine_width() -> Result<(), &'static str> {
        let x = Count::from_u64(u64::MAX);
        let two = Count::from_u64(2);
        let sum = ok(x.try_add(&two))?;
        let product = ok(x.try_mul(&two))?;
        let restored = ok(sum.try_sub_known(&two))?;
        assert_eq!(sum, ok(Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 1]))?);
        assert_eq!(
            product,
            ok(Count::from_be_bytes(&[1, 255, 255, 255, 255, 255, 255, 255, 254]))?
        );
        assert_eq!(restored, x);
        Ok(())
    }

    /// ´test:unit:backing-conversion-only-after-exact-comparison´
    #[test]
    fn backing_conversion_only_after_exact_comparison() -> Result<(), &'static str> {
        let over = ok(Count::from_u64(u64::MAX).try_add(&Count::from_u64(1)))?;
        assert_eq!(over.backed_offset(), None);
        assert_eq!(Count::from_u64(3).backed_offset(), Some(3));
        Ok(())
    }

    /// ´test:unit:wide-natural-copy-product-and-normalization´
    #[test]
    fn wide_natural_copy_product_and_normalization() -> Result<(), &'static str> {
        let large = ok(Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))?;
        assert_eq!(large.logical_width(), 5);
        let copy = ok(large.try_clone())?;
        assert_eq!(copy, large);
        let twice = ok(large.try_mul(&Count::from_u64(2)))?;
        assert_eq!(twice.logical_width(), 5);
        assert_eq!(ok(twice.try_sub_known(&large))?, large);
        let zero = ok(large.try_sub_known(&large))?;
        assert_eq!(zero.logical_width(), 1);
        assert_eq!(zero, Count::zero());
        Ok(())
    }

    /// ´test:unit:prepared-wide-acquisition-uses-exact-limbs´
    #[test]
    fn prepared_wide_acquisition_uses_exact_limbs() -> Result<(), &'static str> {
        let capacity = ok(Count::from_be_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]))?;
        let prepared_width = capacity.logical_width().checked_add(1).ok_or("width")?;
        let mut live = Count::zero();
        ok(live.prepare_width(prepared_width))?;
        live.add_acquired(&capacity);
        assert_eq!(live, capacity);
        let mut peak = Count::zero();
        ok(peak.prepare_width(prepared_width))?;
        peak.assign_prepared(&live);
        assert_eq!(peak, capacity);
        Ok(())
    }

    /// ´test:unit:narrowed-count-reads-zero-above-its-width´
    #[test]
    fn narrowed_count_reads_zero_above_its_width() -> Result<(), &'static str> {
        // 2^128 - 1 fills all four inline limbs with 0xffff_ffff before the counter widens.
        let mut held = ok(Count::from_be_bytes(&[0xff; 16]))?;
        ok(held.prepare_width(5))?;
        ok(held.add_prepared(&Count::from_u64(1)))?;
        assert_eq!(held.logical_width(), 5);
        // 2^128 - (2^128 - 7) = 7 narrows the counter back to one inline limb.
        let mut subtrahend = [0xff_u8; 16];
        subtrahend[15] = 0xf9;
        assert!(held.sub_assign_known(&ok(Count::from_be_bytes(&subtrahend))?));
        assert_eq!(held, Count::from_u64(7));
        // 7 + 2^32 = 0x1_0000_0007; a stale second limb would give 2^64 + 7 instead.
        ok(held.add_prepared(&Count::from_u64(0x1_0000_0000)))?;
        assert_eq!(held, Count::from_u64(0x1_0000_0007));
        Ok(())
    }
}

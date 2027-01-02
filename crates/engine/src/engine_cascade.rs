//! Cascade uses a frozen cast event and exact public exiled incarnations.
use super::*;
use crate::cards::{CastFilter, StaticAbilityFragment};
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CascadeView {
    pub controller: Player,
    pub maximum_mana_value: u64,
    pub exiled: Vec<ObjectRef>,
    /// Discover puts this card into its owner's hand if it was not cast.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discovered: Option<ObjectRef>,
    /// A Breaching-style instruction leaves the rest of its exiles in exile.
    #[serde(skip_serializing_if = "is_false")]
    pub keep_exiled: bool,
    /// The found nonland remains exiled when the controller declines to cast it.
    #[serde(skip_serializing_if = "is_false")]
    pub leave_discovered_exiled: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DiscoverResult {
    amount: u64,
    hit_mana_value: Option<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
enum ExileCastMode {
    Cascade,
    Discover(u64),
    LesserLegendary,
    DifferentName(&'static str),
    SharingCardType(u16),
    ExchangeCastSpell {
        kinds: u16,
        original: Option<ObjectRef>,
    },
    InstantSorceryFrom(Player),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CascadeState {
    Active {
        view: CascadeView,
        discover: Option<DiscoverResult>,
    },
    Discovered(DiscoverResult),
    CastAndHand {
        player: Player,
        bottom: legality_work::Rows<ObjectRef>,
        choosing_hand: bool,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CascadeState {
    pub(super) fn view(&self) -> Option<&CascadeView> {
        match self {
            Self::Active { view, .. } => Some(view),
            Self::Discovered(_) | Self::CastAndHand { .. } => None,
        }
    }

    pub(super) fn owned_bytes(&self) -> usize {
        let exiled = match self {
            Self::Active { view, .. } => view.exiled.len(),
            Self::CastAndHand { bottom, .. } => bottom.len(),
            Self::Discovered(_) => 0,
        };
        std::mem::size_of::<Self>() + exiled * std::mem::size_of::<ObjectRef>()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// A granted spell ability belongs to the spell, with immutable provenance
    /// from the granting permanent. Later loss of that permanent cannot erase it.
    pub(super) fn queue_granted_spell_trigger(
        &mut self,
        spell: &SpellView,
        grant: AttachmentTriggerView,
        ability: u16,
    ) {
        let mut trigger = spell.clone();
        trigger.id = self.next_stack_id();
        trigger.kind = StackKind::TriggeredAbility { ability };
        trigger.targets.clear();
        trigger.target_type_slots = None;
        trigger.mode = None;
        trigger.cast_event = spell.actual_cast_event().map(Box::new);
        trigger.cast = None;
        trigger.is_copy = false;
        trigger.related_stack = None;
        trigger.source_ability_origin = grant.origin;
        trigger.attachment_trigger = Some(Box::new(grant));
        self.state.pending_triggers.push(trigger);
    }

    pub(super) fn queue_hand_cascade(&mut self, index: usize) {
        let spell = &self.state.stack[index];
        if spell.is_copy
            || !spell.cast.is_some_and(|c| c.origin == Zone::Hand)
            || !spell
                .source
                .is_some_and(|source| CastFilter::InstantSorcery.matches(source.card))
        {
            return;
        }
        let spell = spell.clone();
        let mut grants = Vec::new();
        for &id in &self.state.static_sources {
            let source = self.object_view(id);
            if source.zone != Zone::Battlefield
                || source.controller != spell.controller
                || !source.printed_abilities_available()
            {
                continue;
            }
            for fragment in source.card.static_fragments() {
                if let StaticAbilityFragment::CascadeFromHand { ability } = *fragment {
                    grants.push((
                        AttachmentTriggerView {
                            grantor: source.reference,
                            granting_card: source.card,
                            recipient: spell.source.or_rollback("cast spell has source").object,
                            defender: None,
                            static_origin: None,
                            granted: true,
                            origin: source.copied_grant_origin(),
                        },
                        ability,
                    ));
                }
            }
        }
        for (grant, ability) in grants {
            self.queue_granted_spell_trigger(&spell, grant, ability);
        }
    }

    pub(super) fn start_cascade(&mut self, item: &SpellView) -> bool {
        let maximum = item
            .cast_event
            .as_ref()
            .map_or_else(|| item.mana_value(), |event| event.mana_value);
        self.start_exile_cast_prefix(item.controller, Some(maximum), ExileCastMode::Cascade)
    }

    pub(super) fn start_discover(&mut self, player: Player, amount: u64) -> bool {
        self.start_exile_cast_prefix(
            player,
            amount.checked_add(1),
            ExileCastMode::Discover(amount),
        )
    }

    pub(super) fn exile_until_lesser_legendary_cast_free(&mut self, item: &SpellView) -> bool {
        let Some(event) = item.cast_event.as_ref() else {
            return false;
        };
        self.start_exile_cast_prefix(
            item.controller,
            Some(event.mana_value),
            ExileCastMode::LesserLegendary,
        )
    }

    pub(super) fn exile_until_lesser_instant_sorcery(&mut self, item: &SpellView) {
        let Some(captured) = &item.copy_event else {
            return;
        };
        let limit = captured.spell.mana_value();
        let mut remainder = Vec::new();
        let mut found = None;
        self.exile_library_prefix(item.controller, |game, object, definition| {
            game.record_zone_reveal(definition, item.controller, Zone::Library);
            if CastFilter::InstantSorcery.matches(definition)
                && definition.fixed_mana_value() < limit
            {
                found = Some(object);
                return true;
            }
            remainder.push(object);
            false
        });
        if let Some(object) = found {
            self.grant_exile_free_permission_until_end(item.controller, object);
        }
        self.bottom_exact_library_exiles(&remainder);
    }

    pub(super) fn counter_target_then_discover(&mut self, item: &SpellView) -> bool {
        let Some((id, amount)) = item.targets.iter().find_map(|bound| {
            let target = self.bound_stack_item(bound)?;
            (target.kind == StackKind::Spell).then(|| (target.id, target.mana_value()))
        }) else {
            return false;
        };
        self.counter_stack_item(id, false);
        self.start_discover(item.controller, amount)
    }

    pub(super) fn counter_target_then_mill_and_cast_different_name(
        &mut self,
        item: &SpellView,
    ) -> bool {
        let Some((id, controller, name)) = item.targets.iter().find_map(|bound| {
            let target = self.bound_stack_item(bound)?;
            let source = target.source?;
            let name = if target.cast.is_some_and(|cast| cast.method.is_face_down()) {
                ""
            } else {
                self.copy_recipe(source.object)
                    .and_then(|recipe| recipe.overrides?.name)
                    .unwrap_or_else(|| source.card.name())
            };
            (target.kind == StackKind::Spell).then_some((target.id, target.controller, name))
        }) else {
            return false;
        };
        self.counter_stack_item(id, false);
        let amount = 1 + self.state.rng.below(3) as usize;
        self.mill_without_resolution_results(controller, amount);
        self.start_exile_cast_prefix(controller, None, ExileCastMode::DifferentName(name))
    }

    pub(super) fn shuffle_target_then_discover(&mut self, item: &SpellView) -> bool {
        let Some(target) = item
            .targets
            .iter()
            .find(|&&bound| self.valid_library_target(item, bound))
            .and_then(|bound| bound.object)
        else {
            return false;
        };
        let owner = self.state.objects[target.card as usize].owner;
        let amount = self.object_mana_value(target.card);
        self.shuffle_target_into_library(item);
        self.start_discover(owner, amount)
    }

    pub(super) fn exile_cast_spell_then_cast_shared_type(&mut self, item: &SpellView) -> bool {
        let Some(event) = item.cast_event.as_deref() else {
            return false;
        };
        let mut kinds = event.kinds;
        let mut original = None;
        if let Some(object) = self.live_cast_spell(item) {
            // Exiling a spell is not countering it. This move also handles
            // split and face-down cards returning to their physical identity.
            let events = self.exile_stack_spell_batch(&[object.card]);
            if let Some(movement) = events.first() {
                kinds = movement.before.kinds;
                if movement.moved && movement.destination == Zone::Exile && movement.was_card {
                    original = Some(movement.after);
                }
            }
            self.finish_zone_events(&events, &[]);
        }
        self.start_exile_cast_prefix(
            event.controller,
            None,
            ExileCastMode::ExchangeCastSpell { kinds, original },
        )
    }

    pub(super) fn exile_until_shared_type_cast(&mut self, player: Player, kinds: u16) -> bool {
        self.start_exile_cast_prefix(player, None, ExileCastMode::SharingCardType(kinds))
    }

    pub(super) fn exile_opposing_library_until_instant_sorcery(
        &mut self,
        caster: Player,
        library: Player,
    ) -> bool {
        self.start_exile_cast_prefix(caster, None, ExileCastMode::InstantSorceryFrom(library))
    }

    fn start_exile_cast_prefix(
        &mut self,
        player: Player,
        maximum: Option<u64>,
        mode: ExileCastMode,
    ) -> bool {
        let legendary = matches!(mode, ExileCastMode::LesserLegendary);
        let library = match mode {
            ExileCastMode::InstantSorceryFrom(library) => library,
            _ => player,
        };
        // Each resolving trigger owns exactly its successful arrivals, even
        // when multiple triggers refer to the same original stack object.
        let exchange = matches!(mode, ExileCastMode::ExchangeCastSpell { .. });
        let mut exiled = match mode {
            ExileCastMode::ExchangeCastSpell {
                original: Some(object),
                ..
            } => vec![object],
            _ => Vec::new(),
        };
        let mut eligible = None;
        let mut hit_mana_value = None;
        self.exile_library_prefix(library, |game, object, definition| {
            exiled.push(object);
            if legendary
                || exchange
                || matches!(
                    mode,
                    ExileCastMode::DifferentName(_)
                        | ExileCastMode::SharingCardType(_)
                        | ExileCastMode::InstantSorceryFrom(_)
                )
            {
                game.record_zone_reveal(definition, library, Zone::Library);
            }
            let mana_value = definition.fixed_mana_value();
            // A land sharing a card type stops the cycling replacement too,
            // though the player may still only cast a spell.
            if (!definition.is_land()
                || exchange
                || matches!(mode, ExileCastMode::SharingCardType(_)))
                && maximum.is_none_or(|limit| mana_value < limit)
                && (!legendary || definition.is_legendary())
                && match mode {
                    ExileCastMode::SharingCardType(kinds) => definition.kind_mask() & kinds != 0,
                    ExileCastMode::ExchangeCastSpell { kinds, .. } => {
                        game.current_kinds(object.card) & kinds != 0
                    }
                    ExileCastMode::InstantSorceryFrom(_) => {
                        CastFilter::InstantSorcery.matches(definition)
                    }
                    ExileCastMode::DifferentName(name) => {
                        crate::cards::SearchFilter::NotNamed(name).matches(definition)
                    }
                    _ => true,
                }
            {
                eligible = Some(object);
                hit_mana_value = Some(mana_value);
                return true;
            }
            false
        });
        self.state.active_resolution_mut().cascade = Some(Box::new(CascadeState::Active {
            view: CascadeView {
                controller: player,
                maximum_mana_value: maximum.unwrap_or(u64::MAX),
                exiled,
                discovered: match mode {
                    ExileCastMode::Cascade
                    | ExileCastMode::DifferentName(_)
                    | ExileCastMode::SharingCardType(_)
                    | ExileCastMode::ExchangeCastSpell { .. }
                    | ExileCastMode::InstantSorceryFrom(_) => None,
                    _ => eligible,
                },
                keep_exiled: false,
                leave_discovered_exiled: legendary,
            },
            discover: match mode {
                ExileCastMode::Discover(amount) => Some(DiscoverResult {
                    amount,
                    hit_mana_value,
                }),
                _ => None,
            },
        }));
        if let Some(object) = eligible {
            let pending = self.state.pending.clone();
            self.offer_resolution_casts(ResolutionFreeCasts {
                maximum_mana_value: if legendary { None } else { maximum },
                ..ResolutionFreeCasts::new(player, Zone::Exile, vec![object], exchange.then_some(1))
            });
            if !exchange
                || self.visit_resolution_casts(player, &mut |action| {
                    matches!(action, Action::CastExiledDuringResolution { .. })
                })
            {
                return true;
            }
            // A land or otherwise uncastable hit still stops the prefix.
            self.finish_resolution_free_casts();
            self.state.pending = pending;
        }
        self.finish_cascade()
    }

    fn exile_library_prefix(
        &mut self,
        player: Player,
        mut stop: impl FnMut(&mut Self, ObjectRef, Card) -> bool,
    ) {
        while let Some(card) = self.top_library_card(player) {
            let definition = self.state.objects[card as usize].card;
            let events = self.move_objects_raw_configured(
                &[card],
                Zone::Exile,
                None,
                BatchMoveCause::ExileLibraryPrefix,
            );
            let moved = events
                .iter()
                .find(|event| event.moved && event.destination == Zone::Exile)
                .map(|event| event.after);
            self.finish_zone_events(&events, &[]);
            if let Some(object) = moved {
                if stop(self, object, definition) {
                    break;
                }
            } else if self.top_library_card(player) == Some(card) {
                // A prevented movement cannot make progress through this library.
                break;
            }
        }
    }

    pub(super) fn exile_until_nonland_grant_free_this_turn(
        &mut self,
        caster: Player,
        library: Player,
    ) {
        self.exile_library_prefix(library, |game, object, definition| {
            if definition.is_land() {
                return false;
            }
            game.grant_exile_free_permission_until_end(caster, object);
            true
        });
    }

    pub(super) fn repeat_exile_nonland_to_hand_then_damage(
        &mut self,
        item: &SpellView,
        repeat_at_mana_value: u64,
    ) {
        let player = item.controller;
        let mut arrivals = 0i128;
        self.exile_library_prefix(player, |game, object, definition| {
            game.record_zone_reveal(definition, player, Zone::Library);
            if game.current_kinds(object.card) & 2 != 0 {
                return false;
            }
            let repeat = game.object_mana_value(object.card) >= repeat_at_mana_value;
            let event = game.move_object(object.card, Zone::Hand);
            if event.moved && event.destination == Zone::Hand {
                game.remember_public_hand(event.after);
                arrivals += 1;
            }
            !repeat
        });
        if arrivals != 0 {
            self.apply_damage_batch(&[DamageEvent {
                source: self.program_damage_source(item),
                target: Target::Player(player),
                amount: arrivals,
                combat: false,
                preventable: true,
            }]);
        }
    }

    pub(super) fn offer_each_library_first_nonland_free_cast(&mut self, caster: Player) -> bool {
        let mut remaining = Vec::new();
        for player in [self.state.active, self.state.active.other()] {
            self.exile_library_prefix(player, |game, object, definition| {
                game.record_zone_reveal(definition, player, Zone::Library);
                if definition.is_land() {
                    return false;
                }
                remaining.push(object);
                true
            });
        }
        if remaining.is_empty() {
            return false;
        }
        self.offer_repeated_exact_free_casts(caster, remaining, Zone::Exile);
        true
    }

    pub(super) fn start_exile_nonlands_cast_one_then_hand(
        &mut self,
        player: Player,
        count: std::num::NonZeroU16,
        maximum_mana_value: u64,
    ) -> bool {
        let mut qualifying = Vec::new();
        let mut bottom = Vec::new();
        self.exile_library_prefix(player, |game, object, definition| {
            // Preserve public information even if the sequence never pauses.
            game.record_zone_reveal(definition, player, Zone::Library);
            if !definition.is_land() && definition.fixed_mana_value() <= maximum_mana_value {
                qualifying.push(object);
                qualifying.len() == usize::from(count.get())
            } else {
                bottom.push(object);
                false
            }
        });
        let resolution = self.state.active_resolution_mut();
        resolution.milled = qualifying.as_slice().into();
        resolution.cascade = Some(Box::new(CascadeState::CastAndHand {
            player,
            bottom: bottom.into(),
            choosing_hand: false,
        }));
        if !qualifying.is_empty() {
            let pending = self.state.pending.clone();
            // Only the exiled card's value determined qualification. Its chosen
            // spell face has no separate mana-value ceiling.
            self.offer_bounded_exact_free_casts(player, qualifying, Zone::Exile, 1);
            if self.visit_resolution_casts(player, &mut |action| {
                matches!(action, Action::CastExiledDuringResolution { .. })
            }) {
                return true;
            }
            self.finish_resolution_free_casts();
            self.state.pending = pending;
        }
        self.finish_cascade()
    }

    pub(super) fn start_exile_until_nonland_cast_or_hand(
        &mut self,
        item: &SpellView,
        maximum_mana_value: impl FnOnce(&Self) -> Option<u64>,
    ) -> bool {
        self.start_exile_until_nonland_cast(item, item.controller, maximum_mana_value, true)
    }

    pub(super) fn start_exile_until_nonland_cast(
        &mut self,
        item: &SpellView,
        library: Player,
        maximum_mana_value: impl FnOnce(&Self) -> Option<u64>,
        uncast_to_hand: bool,
    ) -> bool {
        let mut exiled = Vec::new();
        let mut found = None;
        while let Some(card) = self.top_library_card(library) {
            let events = self.move_objects_raw(&[card], Zone::Exile);
            let moved = events
                .iter()
                .find(|e| e.moved && e.destination == Zone::Exile)
                .map(|event| (event.after, event.before.kinds & 2 == 0));
            self.finish_zone_events(&events, &[]);
            if let Some((object, nonland)) = moved {
                exiled.push(object);
                if nonland {
                    found = Some(object);
                    break;
                }
            } else if self.top_library_card(library) == Some(card) {
                break;
            }
        }
        let Some(object) = found else {
            return false;
        };
        let maximum_mana_value = maximum_mana_value(self);
        self.state.active_resolution_mut().cascade = Some(Box::new(CascadeState::Active {
            view: CascadeView {
                controller: item.controller,
                maximum_mana_value: maximum_mana_value
                    .map_or(u64::MAX, |limit| limit.saturating_sub(1)),
                exiled,
                discovered: Some(object),
                keep_exiled: true,
                leave_discovered_exiled: !uncast_to_hand,
            },
            discover: None,
        }));
        if maximum_mana_value == Some(0) {
            self.finish_cascade();
            return false;
        }
        self.offer_resolution_casts(ResolutionFreeCasts {
            maximum_mana_value,
            ..ResolutionFreeCasts::new(item.controller, Zone::Exile, vec![object], Some(1))
        });
        true
    }
    pub(super) fn finish_cascade(&mut self) -> bool {
        if self.state.resolution_free_casts.is_some() {
            return false;
        }
        if let Some(CascadeState::CastAndHand {
            player,
            choosing_hand,
            ..
        }) = self
            .state
            .resolving
            .as_ref()
            .and_then(|resolution| resolution.cascade.as_deref())
        {
            return self.finish_exile_cast_and_hand(*player, *choosing_hand);
        }
        let Some(state) = self.state.resolving.as_mut().and_then(|r| {
            r.cascade
                .take_if(|state| matches!(state.as_ref(), CascadeState::Active { .. }))
        }) else {
            return false;
        };
        let CascadeState::Active { view, discover } = *state else {
            unreachable!("only active cascades finish")
        };
        if !view.leave_discovered_exiled
            && let Some(object) = view.discovered
            && self.object_ref(object.card) == object
            && self.state.objects[object.card as usize].zone == Zone::Exile
        {
            let event = self.move_object(object.card, Zone::Hand);
            if event.moved && event.destination == Zone::Hand {
                self.remember_public_hand(event.after);
            }
        }
        if !view.keep_exiled {
            let mut exiled = view.exiled;
            if view.leave_discovered_exiled {
                exiled.retain(|object| Some(*object) != view.discovered);
            }
            self.bottom_exact_library_exiles(&exiled);
        }
        if let Some(result) = discover {
            self.state.active_resolution_mut().cascade =
                Some(Box::new(CascadeState::Discovered(result)));
            self.queue_discover_triggers(view.controller, result.amount);
        }
        false
    }

    fn finish_exile_cast_and_hand(&mut self, player: Player, choosing_hand: bool) -> bool {
        let resolution = self.state.active_resolution();
        if choosing_hand && resolution.milled_selection.is_some() {
            return true;
        }
        if !choosing_hand {
            let eligible = resolution
                .milled
                .iter()
                .copied()
                .filter(|&object| {
                    self.object_ref(object.card) == object
                        && self.state.objects[object.card as usize].zone == Zone::Exile
                })
                .collect::<Vec<_>>();
            let resolution = self.state.active_resolution_mut();
            resolution.milled = eligible.into();
            if resolution.milled.len() > 1 {
                if let Some(CascadeState::CastAndHand { choosing_hand, .. }) =
                    resolution.cascade.as_deref_mut()
                {
                    *choosing_hand = true;
                }
                if self.start_milled_selection_for(
                    player,
                    MilledSelectionSpec {
                        filter: MilledFilter::Any,
                        count: MilledCount::Range {
                            minimum: 1,
                            maximum: 1,
                        },
                        destination: MilledDestination::Hand,
                    },
                ) {
                    return true;
                }
            } else if !resolution.milled.is_empty() {
                let eligible = std::mem::take(&mut resolution.milled);
                self.move_milled_selection(player, &eligible, MilledDestination::Hand);
            }
        }
        let resolution = self.state.active_resolution_mut();
        resolution.milled.clear();
        let CascadeState::CastAndHand { bottom, .. } =
            *resolution.cascade.take().or_rollback("cascade")
        else {
            unreachable!("active cast-and-hand sequence");
        };
        self.bottom_exact_library_exiles(&bottom);
        false
    }

    fn bottom_exact_library_exiles(&mut self, exiled: &[ObjectRef]) {
        let mut cards: Vec<_> = exiled
            .iter()
            .filter(|&&r| {
                self.object_ref(r.card) == r
                    && self.state.objects[r.card as usize].zone == Zone::Exile
            })
            .map(|r| r.card)
            .collect();
        if cards.is_empty() {
            return;
        }
        self.state.rng.shuffle(&mut cards);
        let events = self.move_objects_raw_configured(
            &cards,
            Zone::Library,
            None,
            BatchMoveCause::BottomExiledCards,
        );
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn discover_mana_value_shortfall(&self) -> u128 {
        let Some(CascadeState::Discovered(result)) = self
            .state
            .resolving
            .as_ref()
            .and_then(|r| r.cascade.as_deref())
        else {
            return 0;
        };
        result
            .hit_mana_value
            .map_or(0, |mana_value| u128::from(result.amount - mana_value))
    }

    fn queue_discover_triggers(&mut self, player: Player, amount: u64) {
        let sources = self.indexed_trigger_sources(&self.state.draw_sources);
        for (source, grant) in sources {
            if source.zone != Zone::Battlefield || source.controller != player {
                continue;
            }
            for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                if ability.condition.event() == TriggerCondition::DiscoveredYou
                    && self.queue_trigger_from(&source, index, grant.map(Box::new))
                {
                    self.state
                        .pending_trigger_mut()
                        .set_event_object(EventObjectView {
                            object: source.reference,
                            facts: EventObjectFacts::DiscoverAmount(amount),
                            semantic_objects: None,
                            conniver_creature: None,
                            subtype_lki: None,
                        });
                }
            }
        }
    }
}

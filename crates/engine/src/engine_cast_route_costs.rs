//! A permission route freezes its own mana and nonmana costs independently
//! from any other permission to cast the same card from a graveyard.
use super::*;
use crate::cards::{CastFilter, StaticAbilityFragment};

pub(super) trait GraveyardCastCosts {
    fn self_graveyard_alternative_mana(self) -> Option<ManaCost>;
    fn guarded_graveyard_alternative(self) -> Option<crate::cards::GuardedGraveyardAlternative>;
    fn self_graveyard_cast_cost(self) -> Option<(u32, AdditionalCost)>;
}

impl GraveyardCastCosts for Card {
    fn self_graveyard_alternative_mana(self) -> Option<ManaCost> {
        let extras = crate::cards::authored::rules(self)?.extras;
        extras
            .guarded_graveyard_alternative
            .map(|rule| rule.mana)
            .or(extras.self_graveyard_alternative_mana)
    }

    fn guarded_graveyard_alternative(self) -> Option<crate::cards::GuardedGraveyardAlternative> {
        crate::cards::authored::rules(self)?
            .extras
            .guarded_graveyard_alternative
    }

    fn self_graveyard_cast_cost(self) -> Option<(u32, AdditionalCost)> {
        self.static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
            .find_map(|fragment| {
                if let StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
                    life,
                    additional,
                } = *fragment
                {
                    Some((life, additional))
                } else {
                    None
                }
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn self_graveyard_cast_cost(&self) -> Option<(u32, AdditionalCost)> {
        self.origin_additional_cost
            .and_then(Card::self_graveyard_cast_cost)
            .or_else(|| {
                self.item
                    .cast
                    .filter(|cast| cast.method == CastMethod::GraveyardAdditionalCosts)
                    .and_then(|cast| {
                        cast.physical_card
                            .unwrap_or(self.item.source?.card)
                            .self_graveyard_cast_cost()
                    })
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn self_graveyard_cost_route_available(
        &self,
        player: Player,
        id: CardId,
        sorcery: bool,
    ) -> bool {
        let object = &self.state.objects[id as usize];
        object.zone == Zone::Graveyard
            && object.owner == player
            && object.is_card()
            && (object.card.self_graveyard_cast_cost().is_some()
                || object.card.self_graveyard_alternative_mana().is_some())
            && self.permitted_cast_available(
                player,
                id,
                CastMethod::GraveyardAdditionalCosts,
                CastFace::Normal,
                sorcery,
                false,
            )
    }
    pub(super) fn graveyard_life_cast_rules(
        &self,
        actor: Player,
    ) -> Vec<(CastFilter, u32, Option<CounterKind>)> {
        let mut rules = Vec::new();
        for &id in &self.state.static_sources {
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield || provider.controller != actor {
                continue;
            }
            for fragment in provider
                .card
                .static_ability_groups()
                .iter()
                .flat_map(|g| g.fragments)
            {
                let rule = match *fragment {
                    StaticAbilityFragment::CastFromGraveyardWithLife {
                        filter,
                        life,
                        entry_counter,
                    } => (filter, life, Some(entry_counter)),
                    StaticAbilityFragment::CastFromGraveyardWithLifeDuringOwnTurn {
                        filter,
                        life,
                    } if self.state.active == actor => (filter, life, None),
                    _ => continue,
                };
                if self.continuous_fragment_available(id, |found| std::ptr::eq(found, fragment)) {
                    rules.push(rule);
                }
            }
        }
        rules
    }

    pub(super) fn visit_graveyard_life_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        rules: &[(CastFilter, u32, Option<CounterKind>)],
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if rules.is_empty()
            || object.zone != Zone::Graveyard
            || object.owner != actor
            || !object.is_card()
        {
            return false;
        }
        // Preserve provider order and the first matching route for each
        // price. A failed filter must not suppress a later permission.
        let reference = self.object_ref(card);
        let distinct_prices = |definition| {
            let mut offered = linear::IdSet::default();
            legality_work::rows(rules)
                .iter()
                .filter_map(move |&(filter, life, counter)| {
                    let key = (u128::from(life) << 32) | counter.map_or(0, |kind| 1 + kind as u128);
                    if offered.contains(key)
                        || !self.proposed_spell_matches(actor, reference, definition, filter)
                    {
                        return None;
                    }
                    offered.insert(key);
                    Some((life, counter))
                })
        };
        if let Some(spell) = self.disguise_cast_definition(card) {
            for (life, entry_counter) in distinct_prices(spell) {
                if self.permitted_cast_with_origin_rules(
                    actor,
                    card,
                    CastMethod::Disguise,
                    CastFace::Normal,
                    sorcery,
                    false,
                    None,
                    None,
                    Some(life),
                    false,
                ) && emit(Action::AnnounceGraveyardWithLife {
                    object: reference,
                    face: CastFace::Normal,
                    method: CastMethod::Disguise,
                    flash_surcharge: false,
                    life,
                    entry_counter,
                }) {
                    return true;
                }
            }
        }
        for (face, definition) in
            CastFace::choices(object.card).map(|face| (face, face.definition(object.card)))
        {
            let Some(definition) = definition.filter(|d| !d.is_land()) else {
                continue;
            };
            for (life, entry_counter) in distinct_prices(definition) {
                if self.visit_paid_cast_alternative_face(
                    actor,
                    card,
                    face,
                    sorcery,
                    PaidCastOrigin::GraveyardLife {
                        life,
                        entry_counter,
                    },
                    cast_alternatives,
                    emit,
                ) {
                    return true;
                }
                let free = self.filtered_free_cast_available(actor, definition)
                    || self.turn_free_creature_available(actor, definition);
                let sneak = face == CastFace::Normal
                    && self.state.active == actor
                    && self.state.step == Step::Blockers
                    && self.has_sneak_cost(actor, card);
                for (method, available) in [
                    (CastMethod::Normal, true),
                    (CastMethod::Free, free),
                    (CastMethod::Sneak, sneak),
                ] {
                    if !available {
                        continue;
                    }
                    for flash_surcharge in [false, true] {
                        if flash_surcharge
                            && (method == CastMethod::Sneak
                                || definition.flash_surcharge().is_none())
                        {
                            continue;
                        }
                        if self.permitted_cast_with_origin_rules(
                            actor,
                            card,
                            method,
                            face,
                            sorcery,
                            flash_surcharge,
                            None,
                            None,
                            Some(life),
                            false,
                        ) && emit(Action::AnnounceGraveyardWithLife {
                            object: self.object_ref(card),
                            face,
                            method,
                            flash_surcharge,
                            life,
                            entry_counter,
                        }) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    pub(super) fn self_graveyard_cast_entry_counter(
        &self,
        actor: Player,
        reference: ObjectRef,
    ) -> Option<CounterKind> {
        let object = &self.state.objects[reference.card as usize];
        if object.zone != Zone::Graveyard
            || object.owner != actor
            || !object.is_card()
            || self.object_ref(reference.card) != reference
        {
            return None;
        }
        object
            .card
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::SelfGraveyardCastIfWithCounter { condition, counter }
                    if self.stat_value(condition, reference, actor) != 0 =>
                {
                    Some(counter)
                }
                _ => None,
            })
    }

    pub(super) fn visit_self_graveyard_counter_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = self.object_ref(card);
        if self
            .self_graveyard_cast_entry_counter(actor, object)
            .is_none()
        {
            return false;
        }
        let face = CastFace::Normal;
        if self.visit_paid_cast_alternative_face(
            actor,
            card,
            face,
            sorcery,
            PaidCastOrigin::SelfGraveyardWithCounter { object },
            cast_alternatives,
            emit,
        ) {
            return true;
        }
        let definition = self.state.objects[card as usize].card;
        let free = self.filtered_free_cast_available(actor, definition)
            || self.turn_free_creature_available(actor, definition);
        let sneak = self.state.active == actor
            && self.state.step == Step::Blockers
            && self.has_sneak_cost(actor, card);
        for (method, available) in [
            (CastMethod::Normal, true),
            (CastMethod::Free, free),
            (CastMethod::Sneak, sneak),
        ] {
            if !available {
                continue;
            }
            for flash_surcharge in [false, true] {
                if flash_surcharge && method == CastMethod::Sneak {
                    continue;
                }
                if self.permitted_cast_available(
                    actor,
                    card,
                    method,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(Action::AnnounceSelfGraveyardWithCounter {
                    object,
                    method,
                    flash_surcharge,
                }) {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn start_graveyard_cast_with_terms(
        &mut self,
        actor: Player,
        card: CardId,
        face: CastFace,
        method: CastMethod,
        flash_surcharge: bool,
        (life, entry_counter): (Option<u32>, Option<CounterKind>),
    ) {
        let mut item = if method == CastMethod::Disguise {
            self.cast_disguised_item(actor, card)
        } else {
            let mut item = self.cast_item(actor, card, [0; 6]);
            self.set_cast_face(&mut item, face);
            item
        };
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.method = method;
        cast.flash_surcharge = flash_surcharge;
        if method == CastMethod::Sneak {
            Self::configure_sneak(&mut item);
        } else if method == CastMethod::Free
            && item.source.or_rollback("object source").card.x_symbols() != 0
        {
            item.x = Some(0);
        }
        if let Some(counter) = entry_counter {
            self.record_cast_entry_counters(
                item.source.or_rollback("object source").object,
                counter,
                1,
            );
        }
        self.open_payment_announcement_with_origin_rules(
            item,
            Counters::default(),
            None,
            None,
            None,
            life,
        );
    }
    pub(super) fn exile_library_top_face_down_play(
        &mut self,
        item: &SpellView,
        libraries: PlayerSet,
        beneficiaries: PlayerSet,
        amount: u16,
        spend_any_mana: bool,
    ) {
        if item.source.is_none() {
            return;
        }
        let libraries = self.program_players(libraries, item).collect::<Vec<_>>();
        let beneficiaries = self
            .program_players(beneficiaries, item)
            .collect::<Vec<_>>();
        if beneficiaries.is_empty() {
            return;
        }
        for owner in libraries {
            let ids = exile::top_library_cards(self, owner, u128::from(amount));
            // The look precedes replacement planning for exile. Only the
            // current top has a library-top observation before the batch.
            if let Some(&id) = ids.first() {
                let object = self.object_ref(id);
                for &player in &beneficiaries {
                    self.remember_private_library_top(owner, player, object);
                }
            }
            let events = self.move_objects_raw(&ids, Zone::Exile);
            // A replacement may leave one of the looked-at cards on top.
            // Preserve that exact private knowledge after the batch changes
            // the top; cards that were exiled get their own hidden rows below.
            if let Some(top) = self.top_library_card(owner)
                && ids.contains(&top)
            {
                let object = self.object_ref(top);
                for &player in &beneficiaries {
                    self.remember_private_library_top(owner, player, object);
                }
            }
            for event in &events {
                if !event.moved || event.destination != Zone::Exile {
                    continue;
                }
                self.grant_face_down_exile_play(event.after, &beneficiaries, spend_any_mana);
            }
            self.finish_zone_events(&events, &[]);
        }
    }
}

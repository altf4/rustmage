//! Order as-entry keyword choices on the exact prospective permanent.
//! Each Riot is independent. Declining Unleash does not confer haste.
use super::ability_world::CharacteristicWorld;
use super::entries::{EntryBatch, EntryMove};
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Preparation {
    pub remaining: usize,
    pub can_add_counter: bool,
    pub haste: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ChoiceOrder {
    pub order: legality_work::Rows<usize>,
    pub next: usize,
    /// Only the next replacement is locked. Multiple instances of Riot
    /// can straddle Tribute, so the chooser orders them one at a time.
    pub tribute_first: Option<bool>,
}

/// Conservative entry scheduling. Exact recipients and live ability removal
/// are decided by the prospective layer-six calculation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub(super) struct GrantRecipients {
    nontokens: bool,
    tokens: bool,
}

impl GrantRecipients {
    fn include_definition(&mut self, definition: Card) {
        for fragment in definition.static_fragments() {
            match fragment {
                StaticAbilityFragment::GrantRiotToOtherControlledSubtype(_) => {
                    self.nontokens = true;
                    self.tokens = true;
                }
                StaticAbilityFragment::KeywordGrant(grant)
                | StaticAbilityFragment::StaticRuleGrant(grant)
                    if grant.keywords.contains(Keywords::RIOT) =>
                {
                    let tokens = match grant.recipients {
                        crate::cards::KeywordRecipients::Matching(filter) => filter.tokens,
                        _ => None,
                    };
                    self.nontokens |= tokens != Some(true);
                    self.tokens |= tokens != Some(false);
                }
                _ => {}
            }
            if self.nontokens && self.tokens {
                break;
            }
        }
    }

    fn includes(self, token: bool) -> bool {
        if token { self.tokens } else { self.nontokens }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn grants_riot<W: CharacteristicWorld + ?Sized>(world: &W) -> GrantRecipients {
    let mut recipients = GrantRecipients::default();
    for &id in world.static_sources() {
        if world.object(id).zone == Zone::Battlefield {
            recipients.include_definition(world.definition(id));
            if recipients.nontokens && recipients.tokens {
                break;
            }
        }
    }
    recipients
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn potential(m: &EntryMove, grants: GrantRecipients) -> bool {
    let token = m.token_creation || m.before.is_token();
    !m.skipped
        && m.before.zone != Zone::Battlefield
        && m.destination == Zone::Battlefield
        && (grants.includes(token)
            || m.before.keywords.contains(Keywords::RIOT)
            || m.before.card.keywords().contains(Keywords::RIOT)
            || m.copy_preparation
                .as_ref()
                .and_then(|copy| copy.recipe)
                .is_some_and(|recipe| {
                    recipe.intrinsic_keywords().contains(Keywords::RIOT)
                        || recipe
                            .overrides
                            .is_some_and(|values| values.keywords.contains(Keywords::RIOT))
                }))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryMove {
    pub(super) fn has_unleash(&self) -> bool {
        !self.skipped
            && self.before.zone != Zone::Battlefield
            && self.destination == Zone::Battlefield
            && self.face_down.is_none()
            && self.intrinsic_entry_card().is_some_and(printed_unleash)
    }

    pub(super) fn apply_riot(&mut self, counters: usize, haste: usize) {
        let riot = self.riot.as_mut().or_rollback("prepared Riot");
        debug_assert!(counters == 0 || riot.can_add_counter);
        riot.remaining -= counters + haste;
        riot.haste |= haste != 0;
        self.counters.add(
            CounterKind::PlusOne,
            u64::try_from(counters).capacity("Riot counter amount exhausted"),
        );
    }

    pub(super) fn has_riot_haste(&self) -> bool {
        self.riot.is_some_and(|riot| riot.haste)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryBatch {
    pub(super) fn current_entry_keyword(&self) -> Option<usize> {
        let riot = self.keyword_choices.as_ref()?;
        riot.order.get(riot.next).copied()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl roles::RoleState {
    pub(super) fn grant_riot_haste(&mut self, recipient: ObjectRef) {
        let timestamp = self.next_timestamp();
        self.keyword_effects.push(KeywordEffectView {
            recipient,
            origin: KeywordEffectOrigin::Riot,
            keywords: Keywords::HASTE,
            rules: Keywords::NONE,
            timestamp,
            expires_turn: None,
        });
    }
}

fn printed_unleash(card: Card) -> bool {
    card.static_fragments()
        .any(|fragment| matches!(fragment, StaticAbilityFragment::Unleash))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryUnleashChoiceView {
    /// A face-up entry reveals the card, but hidden-zone slots remain private.
    pub card: Card,
    pub entrant: Option<ObjectRef>,
    pub counter: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryRiotChoiceView {
    pub entrant: ObjectRef,
    pub remaining: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn grant_cast_mana_riot(&mut self, item: &mut SpellView, instances: u64) {
        if instances == 0 {
            return;
        }
        let spell = item.source.or_rollback("paid spell source").object;
        for _ in 0..instances {
            self.grant_stack_keywords_expiring(spell, Keywords::RIOT, None);
        }
        item.source_keywords = item.source_keywords.union(Keywords::RIOT);
    }

    pub(super) fn may_have_entry_keyword_choice(&self, card: Card, token: bool) -> bool {
        card.tribute().is_some()
            || printed_unleash(card)
            || card.keywords().contains(Keywords::RIOT)
            || grants_riot(self).includes(token)
    }

    pub(super) fn advance_entry_keyword_choices(&mut self) -> bool {
        while let Some(index) = self
            .state
            .entry_batch
            .as_deref()
            .and_then(EntryBatch::current_entry_keyword)
        {
            let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
            let movement = &batch.moves[index];
            // These choices have the same controller. Both additions go
            // through the joint entry counter replacement pass below.
            if movement.unleash.is_none()
                && movement.has_unleash()
                && !self.entry_plus_one_prohibited(batch, movement)
            {
                self.state.pending = Pending::EntryUnleash {
                    player: movement.controller,
                };
                return true;
            }
            let offer = if movement.skipped || movement.destination != Zone::Battlefield {
                None
            } else {
                movement.riot.or_else(|| self.preview_entry_riot(movement))
            };
            let tribute_first = batch
                .keyword_choices
                .as_ref()
                .or_rollback("entry keywords")
                .tribute_first;
            if tribute_first.is_none()
                && movement.tribute.is_none()
                && offer.is_some_and(|riot| riot.remaining > 0 && riot.can_add_counter)
                && movement.tribute_amount().is_some()
            {
                let player = movement.controller;
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .moves[index]
                    .riot = offer;
                self.state.pending = Pending::EntryTributeOrder { player };
                return true;
            }
            if tribute_first != Some(false) && self.offer_entry_tribute(index) {
                return true;
            }
            let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
            let movement = &mut batch.moves[index];
            if let Some(offer) = offer.filter(|offer| offer.remaining != 0) {
                movement.riot = Some(offer);
                if offer.can_add_counter {
                    self.state.pending = Pending::EntryRiot {
                        player: movement.controller,
                    };
                    return true;
                }
                // CR702.136b forces haste when no counter can be placed.
                movement.apply_riot(0, offer.remaining);
            }
            batch
                .keyword_choices
                .as_mut()
                .or_rollback("entry keyword")
                .next += 1;
        }
        false
    }

    pub(super) fn choose_entry_unleash(&mut self, counter: bool) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let index = batch.current_entry_keyword().or_rollback("current unleash");
        let movement = &mut batch.moves[index];
        movement.unleash = Some(counter);
        if counter {
            movement.counters.add(CounterKind::PlusOne, 1);
        }
    }

    pub(super) fn entry_unleash_view(&self, viewer: Player) -> Option<EntryUnleashChoiceView> {
        let batch = self.state.entry_batch.as_ref()?;
        let movement = &batch.moves[batch.current_entry_keyword()?];
        if !matches!(self.state.pending, Pending::EntryUnleash { .. }) && movement.unleash.is_none()
        {
            return None;
        }
        Some(EntryUnleashChoiceView {
            card: movement.before.card,
            entrant: self
                .entry_keyword_reference_visible(movement, viewer)
                .then_some(movement.before.reference),
            counter: movement.unleash,
        })
    }

    pub(super) fn entry_unleash_answers(&self, viewer: Player) -> Vec<EntryUnleashChoiceView> {
        let Some(batch) = self.state.entry_batch.as_deref() else {
            return Vec::new();
        };
        let Some(order) = &batch.keyword_choices else {
            return Vec::new();
        };
        let visible =
            entries::batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        order
            .order
            .iter()
            .take(order.next + 1)
            .filter_map(|&index| {
                let movement = &batch.moves[index];
                let answer = movement.unleash?;
                let show = visible(movement)
                    && (movement.before.zone != Zone::Library
                        || self.may_see_library_top_reference(viewer, movement.before.owner));
                Some(EntryUnleashChoiceView {
                    card: movement.before.card,
                    entrant: show.then_some(movement.before.reference),
                    counter: Some(answer),
                })
            })
            .collect()
    }

    pub(super) fn choose_entry_riot(&mut self, counter: bool) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let index = batch.current_entry_keyword().or_rollback("current riot");
        batch
            .keyword_choices
            .as_mut()
            .or_rollback("entry keywords")
            .tribute_first = None;
        batch.moves[index].apply_riot(usize::from(counter), usize::from(!counter));
    }

    /// Revealing a face does not disclose a hidden library slot.
    pub(super) fn entry_keyword_reference_visible(
        &self,
        movement: &EntryMove,
        viewer: Player,
    ) -> bool {
        (movement.before.zone != Zone::Library
            || self.may_see_library_top_reference(viewer, movement.before.owner))
            && entries::visible_mask(
                movement,
                self.information_mask(viewer),
                &self.state.known_hand,
            )
    }

    pub(super) fn entry_riot_view(&self, viewer: Player) -> Option<EntryRiotChoiceView> {
        if !matches!(
            self.state.pending,
            Pending::EntryRiot { .. } | Pending::EntryTributeOrder { .. }
        ) {
            return None;
        }
        let batch = self.state.entry_batch.as_ref()?;
        let movement = &batch.moves[batch.current_entry_keyword()?];
        self.entry_keyword_reference_visible(movement, viewer)
            .then(|| EntryRiotChoiceView {
                entrant: movement.before.reference,
                remaining: movement.riot.or_rollback("riot").remaining,
            })
    }
}

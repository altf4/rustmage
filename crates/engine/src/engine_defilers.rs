//! Defilers offer separate life costs before the spell's total is locked.
use super::*;
use crate::cards::{ChoiceColor, StaticAbilityFragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DefilerOffer {
    pub source: ObjectRef,
    pub color: ChoiceColor,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DefilerSelection {
    offers: Vec<DefilerOffer>,
    next: usize,
    reductions: [u32; 5],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DefilerSelection {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of_val(self.offers.as_slice())
    }

    fn is_complete(&self) -> bool {
        self.next == self.offers.len()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn apply_defiler_reductions(&self, mut cost: ManaCost) -> ManaCost {
        if let Some(selection) = &self.defiler_selection {
            for (required, reduction) in cost.colored.iter_mut().zip(selection.reductions) {
                *required = required.saturating_sub(reduction);
            }
        }
        cost
    }

    fn add_defiler_life(&mut self, color: usize) {
        let selection = self.defiler_selection.as_mut().unwrap();
        selection.reductions[color] = selection.reductions[color]
            .checked_add(1)
            .capacity("Defiler reduction exhausted");
        self.add_target_life_costs(std::iter::once(2));
    }

    fn choose_defiler_offer(&mut self, pay: bool) {
        let selection = self.defiler_selection.as_mut().unwrap();
        let color = selection.offers[selection.next].color.index();
        selection.next += 1;
        if pay {
            self.add_defiler_life(color);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn visit_defiler_offers(
        &self,
        actor: Player,
        object: ObjectRef,
        definition: Card,
        colors: u8,
        mut visit: impl FnMut(DefilerOffer) -> bool,
    ) -> bool {
        if colors == 0
            || self.spell_face_kinds_for(actor, object, definition)
                & (crate::cards::PERMANENT_KINDS & !2)
                == 0
        {
            return false;
        }
        for &id in &self.state.static_sources {
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield || object.controller != actor {
                continue;
            }
            for fragment in object
                .card
                .static_ability_groups()
                .iter()
                .flat_map(|group| group.fragments)
            {
                let StaticAbilityFragment::OptionalLifeForColoredPermanent(color) = *fragment
                else {
                    continue;
                };
                if colors & (1 << color.index()) != 0
                    && self.continuous_fragment_available(id, |candidate| {
                        std::ptr::eq(candidate, fragment)
                    })
                    && visit(DefilerOffer {
                        source: self.object_ref(id),
                        color,
                    })
                {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn has_defiler_offer(&self, actor: Player, card: CardId, definition: Card) -> bool {
        let object = self.object_ref(card);
        let colors = if self.state.objects[card as usize].card == definition {
            self.copy_recipe(object)
                .and_then(|recipe| recipe.color_override)
                .unwrap_or_else(|| definition.colors())
        } else {
            definition.colors()
        };
        self.visit_defiler_offers(actor, object, definition, colors, |_| true)
    }

    pub(super) fn item_has_defiler_offer(&self, item: &SpellView) -> bool {
        item.kind == StackKind::Spell
            && item.source.is_some_and(|source| {
                self.visit_defiler_offers(
                    item.controller,
                    source.object,
                    source.card,
                    source.facts.colors,
                    |_| true,
                )
            })
    }

    fn defiler_offers(&self, item: &SpellView) -> Vec<DefilerOffer> {
        let mut offers = Vec::new();
        if item.kind == StackKind::Spell {
            let source = item.source.expect("a spell has a source");
            self.visit_defiler_offers(
                item.controller,
                source.object,
                source.card,
                source.facts.colors,
                |offer| {
                    offers.push(offer);
                    false
                },
            );
        }
        offers
    }

    pub(super) fn begin_defiler_choices(&mut self) -> bool {
        let a = self.state.announcing.as_ref().unwrap();
        if !a.pay_window || a.item.kind != StackKind::Spell {
            return false;
        }
        if a.defiler_selection.is_none() {
            let offers = self.defiler_offers(&a.item);
            if offers.is_empty() {
                return false;
            }
            self.state.announcing.as_mut().unwrap().defiler_selection =
                Some(Box::new(DefilerSelection {
                    offers,
                    ..DefilerSelection::default()
                }));
        }
        let a = self.state.announcing.as_ref().unwrap();
        if a.defiler_selection.as_ref().unwrap().is_complete() {
            return false;
        }
        self.state.pending = Pending::Defiler {
            player: a.item.controller,
        };
        true
    }

    pub(super) fn defiler_offer_view(&self) -> Option<DefilerOffer> {
        if !matches!(self.state.pending, Pending::Defiler { .. }) {
            return None;
        }
        let selection = self.state.announcing.as_ref()?.defiler_selection.as_ref()?;
        selection.offers.get(selection.next).copied()
    }

    pub(super) fn choose_defiler(&mut self, pay: bool) {
        self.state
            .announcing
            .as_mut()
            .unwrap()
            .choose_defiler_offer(pay);
        self.continue_announcement_choices(false);
    }

    pub(super) fn defiler_choice_fundable(&self, a: &Announcement, pay: bool) -> bool {
        let mut proposal = a.clone();
        proposal.choose_defiler_offer(pay);
        if let Some(cost) = proposal.cost {
            return self.announcement_cost_fundable(&proposal, cost);
        }
        proposal
            .cost_options()
            .any(|cost| self.announcement_cost_fundable(&proposal, cost))
    }

    /// Before choices are final, find a payable completion. Providers of the
    /// same color have identical costs and reductions; speculate by count
    /// rather than exploring all subsets of identical effects.
    pub(super) fn defiler_completion_fundable(
        &self,
        a: &Announcement,
        cost: ManaCost,
    ) -> Option<bool> {
        if !a.pay_window || a.item.kind != StackKind::Spell {
            return None;
        }
        let mut remaining = [0u32; 5];
        if let Some(selection) = &a.defiler_selection {
            for offer in &selection.offers[selection.next..] {
                remaining[offer.color.index()] += 1;
            }
        } else {
            for offer in self.defiler_offers(&a.item) {
                remaining[offer.color.index()] += 1;
            }
        }
        if remaining == [0; 5] {
            return None;
        }
        let mut proposal = a.clone();
        proposal.cost = Some(cost);
        let selection = proposal.defiler_selection.get_or_insert_with(Box::default);
        selection.next = selection.offers.len();
        if !proposal.needs_kicker()
            && !proposal.needs_offspring()
            && !(proposal.forage.is_none()
                && proposal
                    .additional_cost()
                    .is_some_and(forage::is_forage_cost))
        {
            let base = Self::announcement_base_cost(&proposal);
            for (count, required) in remaining.iter_mut().zip(base.colored) {
                *count = (*count).min(required);
            }
        }
        Some(self.visit_defiler_completions(&proposal, cost, &remaining, 0))
    }

    fn visit_defiler_completions(
        &self,
        proposal: &Announcement,
        cost: ManaCost,
        counts: &[u32; 5],
        color: usize,
    ) -> bool {
        let Some(relative) = counts[color..].iter().position(|&count| count > 0) else {
            return self.announcement_cost_fundable(proposal, cost);
        };
        let color = color + relative;
        if self.visit_defiler_completions(proposal, cost, counts, color + 1) {
            return true;
        }
        let mut proposal = proposal.clone();
        (0..counts[color]).any(|_| {
            proposal.add_defiler_life(color);
            self.visit_defiler_completions(&proposal, cost, counts, color + 1)
        })
    }
}

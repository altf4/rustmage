//! CR 702.138. A grant and the card's own escape ability are separate
//! alternative costs. Both keep printed additional payments independent.
use super::*;
use crate::cards::StaticAbilityFragment;

pub(super) trait EscapeCard {
    fn escape_cost(self) -> Option<(ManaCost, u16)>;
}

impl EscapeCard for Card {
    fn escape_cost(self) -> Option<(ManaCost, u16)> {
        crate::cards::authored::rules(self)?.extras.escape_cost
    }
}

pub(super) fn exile_cost(amount: u16) -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::ExileGraveyardCards(u32::from(amount)),
        filter: crate::cards::SacrificeFilter {
            kinds: 0,
            other: true,
            ..cast_costs::ORIGIN_CREATURE_SACRIFICE.filter
        },
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn paying_escape(&self) -> Option<u16> {
        match self.cast_costs.as_ref()?.active_clause()? {
            CastCostClause::Escape(n) => Some(n),
            _ => None,
        }
    }

    pub(super) fn add_escape_cost(&mut self) {
        let amount = match self.item.cast.or_rollback("cast record").method {
            CastMethod::Escape => {
                self.item
                    .source
                    .or_rollback("object source")
                    .card
                    .escape_cost()
                    .or_rollback("escape cost")
                    .1
            }
            CastMethod::GrantedEscape(amount) => amount,
            _ => unreachable!("escape cast"),
        };
        self.add_cast_cost_clause(CastCostClause::Mana);
        if amount != 0 {
            self.add_cast_cost_clause(CastCostClause::Escape(amount));
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn escape_grants(&self, actor: Player) -> Vec<u16> {
        let mut grants = Vec::new();
        let mut seen = linear::IdSet::default();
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
                if let StaticAbilityFragment::GrantGraveyardEscape(amount) = *fragment
                    && self.continuous_fragment_available(id, |found| std::ptr::eq(found, fragment))
                    && seen.insert(amount)
                {
                    grants.push(amount);
                }
            }
        }
        grants
    }

    pub(super) fn visit_escape_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        grants: &[u16],
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> bool {
        let candidate = &self.state.objects[card as usize];
        if !candidate.is_card()
            || candidate.zone != Zone::Graveyard
            || candidate.owner != actor
            || grants.is_empty() && candidate.card.escape_cost().is_none()
        {
            return false;
        }
        let object = self.object_ref(card);
        for face in CastFace::choices(candidate.card) {
            let Some(definition) = face.definition(candidate.card).filter(|d| !d.is_land()) else {
                continue;
            };
            let native = definition.escape_cost().map(|_| None);
            for granted in native.into_iter().chain(grants.iter().copied().map(Some)) {
                let method = granted.map_or(CastMethod::Escape, CastMethod::GrantedEscape);
                for flash_surcharge in [false, true] {
                    if self.permitted_cast_available(
                        actor,
                        card,
                        method,
                        face,
                        sorcery,
                        flash_surcharge,
                    ) && emit(Action::AnnounceEscape {
                        object,
                        face,
                        granted,
                        flash_surcharge,
                    }) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn start_escape(
        &mut self,
        actor: Player,
        object: ObjectRef,
        face: CastFace,
        granted: Option<u16>,
        flash_surcharge: bool,
    ) {
        let mut item = self.cast_item(actor, object.card, [0; 6]);
        self.set_cast_face(&mut item, face);
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.method = granted.map_or(CastMethod::Escape, CastMethod::GrantedEscape);
        cast.flash_surcharge = flash_surcharge;
        if granted.is_none() {
            Self::set_fixed_alternative_x(&mut item);
        }
        self.open_payment_announcement_configured(
            item,
            Counters::default(),
            None,
            None,
            Announcement::add_escape_cost,
        );
    }

    pub(super) fn choose_escape_exile(&mut self, object: ObjectRef, amount: u16) {
        let mut a = self
            .state
            .announcing
            .take()
            .or_rollback("active announcement");
        let costs = a.cast_costs.as_mut().or_rollback("declared costs");
        costs.escape_exiles.push(object);
        if costs.escape_exiles.len() < usize::from(amount) {
            self.state.announcing = Some(a);
            return;
        }
        let index = costs.active.take().or_rollback("active");
        costs.clauses[usize::from(index)].paid = true;
        // Commit the simultaneous exile once. The receipt stays on this
        // clause and cannot overwrite an additional discard or sacrifice.
        self.pay_exile_cost_group(
            &a,
            &a.cast_costs
                .as_ref()
                .or_rollback("declared costs")
                .escape_exiles,
            None,
        );
        self.state.announcing = Some(a);
        if self.state.entry_batch.is_none() && self.state.replacements.is_none() {
            self.finish_announcement();
        }
    }
}

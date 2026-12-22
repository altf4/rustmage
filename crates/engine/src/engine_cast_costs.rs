//! Owned nonmana cost clauses. Mana is committed once before any clause is paid.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CastCostClause {
    Teamwork(u16),
    Blight {
        amount: u16,
        selected: Option<ObjectRef>,
    },
    Casualty(u16),
    Conspire(u16),
    Additional,
    OriginCounters(u16),
    OriginForage,
    OriginEvidence(u64),
    /// One simultaneous group, distinct from the spell's printed additional cost.
    Escape(u16),
    OriginDiscard(Option<ObjectRef>),
    OriginGraveyardExile {
        kinds: u8,
        selected: Option<ObjectRef>,
    },
    SneakReturn(Option<ObjectRef>),
    WebSlingingReturn(Option<ObjectRef>),
    BeamMeUpReturn(Option<ObjectRef>, Option<ObjectRef>),
    /// Exile the activated craft source as its own ordered cost component.
    CraftSource,
    Harmonize(ObjectRef),
    Behold(&'static str),
    RevealHandSubtype(&'static str),
    Mana,
    Life(u32),
    AlternativeLife(u32),
    OriginSacrificeCreature(Option<ObjectRef>),
}

impl CastCostClause {
    pub(super) fn origin_object_payment(self) -> Option<(AdditionalCost, Option<ObjectRef>)> {
        match self {
            Self::OriginDiscard(selected) => Some((equip_costs::discard_cost(), selected)),
            Self::OriginSacrificeCreature(selected) => Some((ORIGIN_CREATURE_SACRIFICE, selected)),
            Self::OriginGraveyardExile { kinds, selected } => Some((
                AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: crate::cards::SacrificeFilter {
                        kinds,
                        ..ORIGIN_CREATURE_SACRIFICE.filter
                    },
                },
                selected,
            )),
            _ => None,
        }
    }

    pub(super) fn with_origin_object(self, selected: ObjectRef) -> Self {
        match self {
            Self::OriginDiscard(_) => Self::OriginDiscard(Some(selected)),
            Self::OriginSacrificeCreature(_) => Self::OriginSacrificeCreature(Some(selected)),
            Self::OriginGraveyardExile { kinds, .. } => Self::OriginGraveyardExile {
                kinds,
                selected: Some(selected),
            },
            _ => unreachable!("object cost clause"),
        }
    }
}

pub(super) const ORIGIN_CREATURE_SACRIFICE: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::Sacrifice,
    filter: crate::cards::SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 1,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
};
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CastCostRow {
    pub clause: CastCostClause,
    pub paid: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CastCostTransaction {
    pub clauses: Vec<CastCostRow>,
    pub active: Option<u16>,
    pub mana_paid: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub teammates: Vec<ObjectRef>,
    /// Declared sacrifice count, independent of spell X and final zone-move results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) sacrifice_discount_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) exile_discount_count: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub escape_exiles: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tap_discount_count: Option<u32>,
    pub mana_closed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) target_mana_value: Option<u64>,
    #[serde(skip)]
    pub(super) origin_forage: Option<Box<forage::ForageSelection>>,
    #[serde(skip)]
    pub(super) paid_evidence: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CastCostTransaction {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.clauses.len() * std::mem::size_of::<CastCostRow>()
            + (self.teammates.len() + self.paid_evidence.len() + self.escape_exiles.len())
                * std::mem::size_of::<ObjectRef>()
            + self
                .origin_forage
                .as_ref()
                .map_or(0, |selection| selection.bytes())
    }

    pub(super) fn active_clause(&self) -> Option<CastCostClause> {
        self.active
            .map(|index| self.clauses[usize::from(index)].clause)
    }

    pub(super) fn paying_origin_forage(&self) -> bool {
        self.active_clause() == Some(CastCostClause::OriginForage)
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn has_ordered_origin_payment(&self) -> bool {
        self.cast_costs.as_ref().is_some_and(|costs| {
            costs.clauses.iter().any(|row| {
                matches!(
                    row.clause,
                    CastCostClause::OriginForage
                        | CastCostClause::OriginEvidence(_)
                        | CastCostClause::Escape(_)
                ) || row.clause.origin_object_payment().is_some()
            })
        })
    }

    pub(super) fn ordered_origin_object_cost(&self) -> Option<CastCostClause> {
        self.cast_costs
            .as_deref()
            .and_then(CastCostTransaction::active_clause)
            .filter(|clause| clause.origin_object_payment().is_some())
    }

    pub(super) fn add_origin_graveyard_exile(&mut self, kinds: u8) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.add_cast_cost_clause(CastCostClause::OriginGraveyardExile {
            kinds,
            selected: None,
        });
    }

    pub(super) fn add_origin_discard_cost(&mut self) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.add_cast_cost_clause(CastCostClause::OriginDiscard(None));
    }

    pub(super) fn add_origin_evidence_cost(&mut self, threshold: u64) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.add_cast_cost_clause(CastCostClause::OriginEvidence(threshold));
    }

    /// The initial craft consumers have exactly a mana cost, source exile, and
    /// one material cost. Other activation shapes retain their existing path.
    pub(super) fn ordered_craft(&self) -> bool {
        let StackKind::ActivatedAbility { ability } = self.item.kind else {
            return false;
        };
        let Some(source) = self.item.source else {
            return false;
        };
        let definition = source.card.activation(ability);
        definition.cost.exile_self
            && definition
                .cost
                .additional
                .is_some_and(|cost| cost.kind.craft_materials().is_some())
            && definition
                .program
                .contains(&Instruction::ReturnCraftedSourceTransformed)
    }
    pub(super) fn craft_source_paid(&self) -> bool {
        self.cast_costs.as_ref().is_some_and(|costs| {
            costs
                .clauses
                .iter()
                .any(|row| row.clause == CastCostClause::CraftSource && row.paid)
        })
    }
    pub(super) fn add_cast_cost_clause(&mut self, clause: CastCostClause) {
        let costs = self.cast_costs.get_or_insert_with(Default::default);
        assert!(!costs.mana_closed, "additional cost declared after payment");
        if !costs.clauses.iter().any(|r| r.clause == clause) {
            costs.clauses.push(CastCostRow {
                clause,
                paid: false,
            });
        }
    }
    pub(super) fn add_origin_life_cost(&mut self, life: u32) {
        if life != 0 {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::Life(life));
        }
    }
    pub(super) fn lock_target_evidence(&mut self, threshold: u64) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.cast_costs.as_mut().unwrap().target_mana_value = Some(threshold);
    }
    pub(super) fn add_target_life_costs(&mut self, fees: impl Iterator<Item = u32>) {
        for amount in fees {
            self.add_cast_cost_clause(CastCostClause::Mana);
            // Each provider contributes a distinct cost even if the amounts coincide.
            self.cast_costs.as_mut().unwrap().clauses.push(CastCostRow {
                clause: CastCostClause::Life(amount),
                paid: false,
            });
        }
    }
    pub(super) fn has_ordered_life_cost(&self) -> bool {
        self.cast_costs.as_ref().is_some_and(|costs| {
            costs
                .clauses
                .iter()
                .any(|row| matches!(row.clause, CastCostClause::Life(_)))
        })
    }
    pub(super) fn initialize_alternative_life(&mut self) {
        if let Some((life, _)) = self.self_graveyard_cast_cost() {
            self.add_cast_cost_clause(CastCostClause::Mana);
            if life != 0 {
                self.add_cast_cost_clause(CastCostClause::Life(life));
            }
        }
        if self
            .item
            .cast
            .is_some_and(|c| c.method.pays_life_for_mana_value())
        {
            self.add_cast_cost_clause(CastCostClause::AlternativeLife(
                u32::try_from(self.item.mana_value()).expect("spell mana value fits life cost"),
            ));
        }
    }
    pub(super) fn initialize_cast_costs(&mut self, improvise: bool) {
        let improvise =
            improvise || self.item.kind == StackKind::Spell && self.tap_payment().is_some();
        self.initialize_alternative_life();
        if self
            .item
            .cast
            .is_some_and(|cast| cast.method.is_harmonize())
            && self.additional_cost().is_some()
        {
            // Even without a helper, mana abilities may create the objects used
            // for an additional payment. Open the same transaction in preflight
            // and in the actual cast before selecting those objects.
            self.add_cast_cost_clause(CastCostClause::Mana);
        }
        if matches!(
            self.limited_cast_permission.as_deref(),
            Some(LimitedCastPermission::GraveyardSource(play))
                if play.kind == SourcePlayKind::GraveyardCastSacrificeCreature
        ) {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::OriginSacrificeCreature(None));
        }
        if let Some(amount) = self.ordered_origin_counter_cost() {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::OriginCounters(amount));
        }
        if self.has_compound_sneak_cost() {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::SneakReturn(None));
        }
        if self
            .item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::WebSlinging)
        {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::WebSlingingReturn(None));
        }
        if let Some(method) = self.item.cast.map(|cast| cast.method).filter(|method| {
            matches!(
                method,
                CastMethod::BeamMeUp | CastMethod::BeamMeUpGranted(_)
            )
        }) {
            self.add_cast_cost_clause(CastCostClause::Mana);
            let provider = match method {
                CastMethod::BeamMeUpGranted(provider) => Some(provider),
                _ => None,
            };
            self.add_cast_cost_clause(CastCostClause::BeamMeUpReturn(None, provider));
        }
        if self.additional_cost().is_some_and(|s| {
            s.kind == EffectChoiceKind::ReturnTappedCreature
                || s.kind.uses_target_mana_value()
                || s.kind == EffectChoiceKind::CollectEvidenceForTargetManaValue
                || matches!(
                    s.kind.payment_kind(),
                    EffectChoiceKind::BeholdMany(_)
                        | EffectChoiceKind::BeholdAndExile
                        | EffectChoiceKind::ChooseControlledOrWarpedCreature
                        | EffectChoiceKind::ChooseControlledOrRevealCreature
                        | EffectChoiceKind::RevealCreatureCard
                        | EffectChoiceKind::BlightCost(_)
                )
        }) {
            self.add_cast_cost_clause(CastCostClause::Mana);
        }
        if self.nonmana_x() || self.cost_discount_count().is_some_and(|count| count != 0) {
            self.add_cast_cost_clause(CastCostClause::Mana);
        }
        if self.item.cast.is_some_and(|cast| cast.beheld == Some(true)) {
            let card = self.item.source.expect("cast source").card;
            let clause = if let Some(cost) = card.reveal_hand_subtype_or_pay() {
                CastCostClause::RevealHandSubtype(cost.subtype)
            } else {
                CastCostClause::Behold(card.behold_cast().expect("behold recipe").subtype)
            };
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(clause);
        }
        if self.item.kind == StackKind::Spell
            && ((self
                .item
                .source
                .expect("cost announcement has object source")
                .card
                .has_convoke()
                || improvise)
                && self.additional_cost().is_some()
                || self
                    .additional_cost()
                    .is_some_and(|s| s.kind.additional_life_payment().is_some()))
        {
            self.cast_costs.get_or_insert_with(Default::default);
        }
        if self.item.cast.is_some_and(|c| c.blight == Some(true)) {
            self.add_cast_cost_clause(CastCostClause::Blight {
                amount: self
                    .item
                    .source
                    .expect("cost announcement has object source")
                    .card
                    .blight()
                    .unwrap()
                    .amount,
                selected: None,
            });
        }
        if self.item.cast.is_some_and(|c| c.teamwork == Some(true)) {
            self.add_cast_cost_clause(CastCostClause::Teamwork(
                self.item
                    .source
                    .expect("cost announcement has object source")
                    .card
                    .teamwork()
                    .unwrap()
                    .minimum,
            ));
        }
        let conspire: Vec<_> = self
            .conspire
            .as_deref()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, r)| r.pay)
            .map(|(i, _)| CastCostClause::Conspire(u16::try_from(i).expect("conspire index")))
            .collect();
        for clause in conspire {
            self.add_cast_cost_clause(clause);
            self.add_cast_cost_clause(CastCostClause::Mana);
        }
        let casualty: Vec<_> = self
            .casualty
            .as_deref()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, r)| r.pay)
            .map(|(i, _)| CastCostClause::Casualty(u16::try_from(i).expect("casualty index")))
            .collect();
        for clause in casualty {
            self.add_cast_cost_clause(clause);
        }
        if matches!(self.item.kind, StackKind::ActivatedAbility { .. })
            && self
                .printed_additional_cost()
                .is_some_and(|spec| spec.kind == EffectChoiceKind::SacrificeAndDiscardCard)
        {
            self.add_origin_discard_cost();
        }
        if self.ordered_craft() {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(CastCostClause::CraftSource);
        }
        if self.cast_costs.is_some()
            && self.item.kind == StackKind::Spell
            && (self
                .item
                .source
                .expect("cost announcement has object source")
                .card
                .has_convoke()
                || improvise
                || self
                    .additional_cost()
                    .is_some_and(|s| s.kind.additional_life_payment().is_some())
                || self
                    .item
                    .cast
                    .is_some_and(|c| c.method.is_harmonize() || c.blight == Some(true)))
        {
            self.add_cast_cost_clause(CastCostClause::Mana);
        }
        if self.cast_costs.is_some()
            && self
                .additional_cost()
                .is_some_and(|spec| spec.kind.generic_reduction_per_card().is_none())
        {
            self.add_cast_cost_clause(CastCostClause::Additional);
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    // Compatibility name: callers ask whether the mana-ability window is closed.
    pub(super) fn cast_costs_mana_paid(&self) -> bool {
        self.state
            .announcing
            .as_ref()
            .and_then(|a| a.cast_costs.as_ref())
            .is_some_and(|c| c.mana_closed)
    }
    pub(super) fn resume_cast_cost_selection(&mut self) {
        if self.cast_costs_mana_paid() && matches!(self.state.pending, Pending::PayCosts { .. }) {
            self.finish_announcement();
        }
    }
    pub(super) fn continue_cast_cost_payment(&mut self, a: &mut Announcement) -> bool {
        let Some(costs) = &mut a.cast_costs else {
            return false;
        };
        costs.mana_closed = true;
        if !costs
            .clauses
            .iter()
            .any(|r| r.clause == CastCostClause::Mana && !r.paid)
        {
            costs.mana_paid = true;
        }
        if let Some(index) = costs.active {
            let clause = costs.clauses[usize::from(index)].clause;
            assert!(matches!(
                clause,
                CastCostClause::Additional
                    | CastCostClause::Mana
                    | CastCostClause::OriginCounters(_)
                    | CastCostClause::OriginForage
                    | CastCostClause::OriginEvidence(_)
            ));
            costs.clauses[usize::from(index)].paid = true;
            costs.active = None;
            if clause == CastCostClause::Mana {
                costs.mana_paid = true;
                self.pay_mana_contributors(a);
                if a.item.kind == StackKind::Spell {
                    self.record_spell_waterbend_costs(a);
                }
            }
            if let CastCostClause::OriginCounters(amount) = clause {
                let selected = a.creature_counter_cost.take().unwrap_or_default();
                assert_eq!(selected.len(), usize::from(amount));
                self.pay_selected_creature_counters(&mut a.item, &selected);
                a.additional = None;
            }
            if clause == CastCostClause::OriginForage {
                let selected = a
                    .cast_costs
                    .as_mut()
                    .unwrap()
                    .origin_forage
                    .take()
                    .expect("origin forage selected");
                self.commit_forage(a.item.controller, &selected);
                if self.state.entry_batch.is_some() || self.state.replacements.is_some() {
                    return true;
                }
            }
            if matches!(clause, CastCostClause::OriginEvidence(_)) {
                self.pay_cast_evidence(a);
                if self.state.entry_batch.is_some() || self.state.replacements.is_some() {
                    return true;
                }
            }
            if clause == CastCostClause::Additional {
                a.additional_paid = true;
                self.pay_additional_cost(a);
                if self.state.entry_batch.is_some() || self.state.replacements.is_some() {
                    return true;
                }
            }
        }
        if costs_unpaid(a) {
            self.state.pending = Pending::CastCosts {
                player: a.item.controller,
            };
            return true;
        }
        false
    }
    pub(super) fn begin_ordered_costs(&mut self) {
        if let Pending::AdditionalCost { player } = self.state.pending {
            self.open_counter_cost_mana(player);
            return;
        }
        let a = self.state.announcing.as_mut().unwrap();
        a.cast_costs.as_mut().unwrap().mana_closed = true;
        self.state.pending = Pending::CastCosts {
            player: a.item.controller,
        };
    }
    pub(super) fn choose_cast_cost(&mut self, index: u16) {
        let mut a = self.state.announcing.take().unwrap();
        let kind = a.cast_costs.as_ref().unwrap().clauses[usize::from(index)].clause;
        a.cast_costs.as_mut().unwrap().active = Some(index);
        match kind {
            CastCostClause::Blight { .. } => {
                self.state.pending = Pending::BlightPayment {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::Teamwork(_) => {
                self.state.pending = Pending::TeamworkPayment {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::Mana => {
                let delving = self.item_delve(&a.item);
                let contributors = a.item.kind == StackKind::Spell
                    && (self.item_convoke(&a.item) || self.item_improvise(&a.item) || delving)
                    || a.tap_payment().is_some();
                if contributors && a.convoke.is_none() {
                    a.convoke = Some(Box::new(convoke::ConvokeSelection::new(
                        a.total_cost.expect("locked mana cost"),
                    )));
                }
                self.state.pending = if self.item_convoke(&a.item) {
                    Pending::Convoke {
                        player: a.item.controller,
                    }
                } else if improvise::potential(
                    self,
                    a.item
                        .source
                        .expect("cost announcement has object source")
                        .card,
                ) {
                    Pending::Improvise {
                        player: a.item.controller,
                    }
                } else if delving {
                    Pending::Delve {
                        player: a.item.controller,
                    }
                } else if let Some(payment) = a.tap_payment() {
                    match payment.kind {
                        waterbend::TapPaymentKind::Waterbend(_) => Pending::Waterbend {
                            player: a.item.controller,
                        },
                        waterbend::TapPaymentKind::Creatures => Pending::CreatureTapPayment {
                            player: a.item.controller,
                        },
                    }
                } else {
                    Pending::PayCosts {
                        player: a.item.controller,
                    }
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::CraftSource => {
                let source = a.item.source.expect("craft has source");
                let view = self.object_view(source.id);
                a.item.source.as_mut().unwrap().facts = DamageFacts::from_view(&view);
                a.item.source_keywords = view.keywords;
                a.item.source_tapped = view.tapped;
                a.item.source_attachment = view.attached_to;
                a.item.source_attached_player = view.attached_to_player;
                self.refresh_enduring_stories();
                let event = self.move_object_raw(source.id, Zone::Exile);
                self.finish_zone_events_with_craft(
                    std::slice::from_ref(&event),
                    &[],
                    Some(a.item.controller),
                );
                a.item.source_move = Some(Box::new(event.source_movement()));
                let costs = a.cast_costs.as_mut().unwrap();
                costs.clauses[usize::from(index)].paid = true;
                costs.active = None;
                self.state.announcing = Some(a);
                self.finish_announcement();
            }
            CastCostClause::Harmonize(object) => {
                let c = a.cast_costs.as_mut().unwrap();
                c.clauses[usize::from(index)].paid = true;
                c.active = None;
                let actor = a.item.controller;
                self.state.announcing = Some(a);
                self.tap_objects_as(actor, &[object.card]);
                self.finish_announcement();
            }
            CastCostClause::Behold(_) | CastCostClause::RevealHandSubtype(_) => {
                self.state.pending = Pending::BeholdCost {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::Life(amount) | CastCostClause::AlternativeLife(amount) => {
                debug_assert!(life_loss::cost_payment_allowed(
                    self,
                    life_loss::CostKind::item(&a.item),
                    i128::from(amount),
                ));
                self.pay_life(a.item.controller, i128::from(amount));
                let c = a.cast_costs.as_mut().unwrap();
                c.clauses[usize::from(index)].paid = true;
                c.active = None;
                self.state.announcing = Some(a);
                self.finish_announcement();
            }
            CastCostClause::Conspire(instance) => {
                self.state.pending = Pending::ConspirePayment {
                    player: a.item.controller,
                    instance,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::Casualty(instance) => {
                self.state.pending = Pending::CasualtyPayment {
                    player: a.item.controller,
                    instance,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::SneakReturn(_) => {
                self.state.pending = Pending::SneakReturnCost {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::WebSlingingReturn(_) => {
                self.state.pending = Pending::WebSlingingReturnCost {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::BeamMeUpReturn(_, _) => {
                self.state.pending = Pending::BeamMeUpReturnCost {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::OriginCounters(amount) => {
                a.additional = None;
                a.creature_counter_cost = Some(Box::default());
                let player = a.item.controller;
                if amount == 0 {
                    a.additional = Some(a.item.source.unwrap().object);
                    self.state.pending = Pending::PayCosts { player };
                    self.state.announcing = Some(a);
                    self.resume_cast_cost_selection();
                } else {
                    self.state.pending = Pending::AdditionalCost { player };
                    self.state.announcing = Some(a);
                }
            }
            CastCostClause::Escape(_)
            | CastCostClause::OriginDiscard(_)
            | CastCostClause::OriginSacrificeCreature(_)
            | CastCostClause::OriginGraveyardExile { .. } => {
                self.state.pending = Pending::AdditionalCost {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::OriginForage => {
                a.cast_costs.as_mut().unwrap().origin_forage =
                    Some(Box::new(forage::ForageSelection {
                        route: None,
                        selected: Default::default(),
                        skip_to: 0,
                    }));
                self.state.pending = Pending::Forage {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::OriginEvidence(_) => {
                self.state.announcing = Some(a);
                self.start_announcement_evidence();
            }
            CastCostClause::Additional => {
                let spec = a.additional_cost().unwrap();
                let p = a.item.controller;
                let selected = a.additional.is_some()
                    || a.additional_group_complete
                    || a.additional_life
                    || a.forage
                        .as_ref()
                        .is_some_and(|selection| selection.complete());
                self.state.announcing = Some(a);
                if selected {
                    self.state.pending = Pending::PayCosts { player: p };
                    self.finish_announcement();
                } else if evidence::threshold(spec).is_some() {
                    self.start_announcement_evidence();
                } else {
                    self.state.pending = if forage::is_forage_cost(spec) {
                        Pending::Forage { player: p }
                    } else {
                        Pending::AdditionalCost { player: p }
                    };
                }
            }
        }
    }
    pub(super) fn pay_origin_object_clause(&mut self, object: ObjectRef, clause: CastCostClause) {
        let announcement = self.state.announcing.as_mut().unwrap();
        let actor = announcement.item.controller;
        let costs = announcement.cast_costs.as_mut().unwrap();
        let active = costs.active.take().unwrap();
        let row = &mut costs.clauses[usize::from(active)];
        row.paid = true;
        row.clause = clause.with_origin_object(object);
        match clause {
            CastCostClause::OriginDiscard(_) => {
                self.discard_batch(&[object.card], None);
            }
            CastCostClause::OriginSacrificeCreature(_) => {
                self.sacrifice_batch(&[(actor, object.card)]);
            }
            CastCostClause::OriginGraveyardExile { .. } => {
                self.move_object_as_exile_cost(object.card, actor);
            }
            _ => unreachable!(),
        }
        if self.state.entry_batch.is_none() && self.state.replacements.is_none() {
            self.finish_announcement();
        }
    }

    pub(super) fn pay_conspire_clause(&mut self, objects: [ObjectRef; 2]) {
        let Pending::ConspirePayment { instance, .. } = self.state.pending else {
            unreachable!()
        };
        let a = self.state.announcing.as_mut().unwrap();
        let row = &mut a.conspire.as_mut().unwrap()[usize::from(instance)];
        row.objects = Some(objects);
        row.paid = true;
        let costs = a.cast_costs.as_mut().unwrap();
        let active = costs.active.take().unwrap();
        costs.clauses[usize::from(active)].paid = true;
        let actor = a.item.controller;
        self.tap_objects_as(actor, &objects.map(|r| r.card));
        self.finish_announcement();
    }
    pub(super) fn pay_casualty_clause(&mut self, object: ObjectRef) {
        let instance = match self.state.pending {
            Pending::CasualtyPayment { instance, .. } => instance,
            _ => unreachable!(),
        };
        let a = self.state.announcing.as_mut().unwrap();
        let row = &mut a.casualty.as_mut().unwrap()[usize::from(instance)];
        row.sacrifice = Some(object);
        row.paid = true;
        let costs = a.cast_costs.as_mut().unwrap();
        let active = costs.active.take().unwrap();
        costs.clauses[usize::from(active)].paid = true;
        let player = a.item.controller;
        self.sacrifice_batch(&[(player, object.card)]);
        if self.state.entry_batch.is_none() {
            self.finish_announcement();
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn costs_unpaid(a: &Announcement) -> bool {
    a.cast_costs
        .as_ref()
        .is_some_and(|c| c.clauses.iter().any(|r| !r.paid))
}

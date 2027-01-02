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
    OriginDiscardNamed {
        name: &'static str,
        selected: Option<ObjectRef>,
    },
    /// The discard half of a printed compound spell cost, separate from its
    /// origin's costs (such as jump-start).
    PrintedDiscard {
        name: Option<&'static str>,
        selected: Option<ObjectRef>,
    },
    OriginGraveyardExile {
        kinds: u8,
        selected: Option<ObjectRef>,
    },
    SneakReturn(Option<ObjectRef>),
    WebSlingingReturn(Option<ObjectRef>),
    BeamMeUpReturn(Option<ObjectRef>, Option<ObjectRef>),
    /// Exile the activated craft source as its own ordered cost component.
    CraftSource,
    /// Sacrifice the exact activated source in its own payment step.
    SacrificeSource,
    /// Mill from the controller's library only on commitment.
    Mill(u16),
    Harmonize(ObjectRef),
    Behold(&'static str),
    RevealHandSubtype(&'static str),
    Mana,
    Life(u32),
    AlternativeLife(u32),
    OriginSacrificeCreature(Option<ObjectRef>),
}

impl CastCostClause {
    /// Use the same cost packet during proposal and after locking the
    /// activation's total. Additional handles the ordinary private discard.
    pub(super) fn activation_mill(cost: ActivationCost) -> impl Iterator<Item = Self> {
        let mill = cost.additional.and_then(|spec| match spec.kind {
            EffectChoiceKind::MillAndDiscard(cards) | EffectChoiceKind::MillCards(cards) => {
                Some(Self::Mill(cards))
            }
            _ => None,
        });
        [
            mill,
            (mill.is_some() && cost.life != 0).then_some(Self::Life(u32::from(cost.life))),
            (mill.is_some() && cost.sacrifice).then_some(Self::SacrificeSource),
        ]
        .into_iter()
        .flatten()
    }

    pub(super) fn activation_discard(kind: EffectChoiceKind) -> Option<Self> {
        match kind {
            EffectChoiceKind::SacrificeAndDiscardCard => Some(Self::OriginDiscard(None)),
            EffectChoiceKind::SacrificePermanentsAndDiscardNamed { name, .. } => {
                Some(Self::OriginDiscardNamed {
                    name,
                    selected: None,
                })
            }
            _ => None,
        }
    }

    pub(super) fn compound_spell_discard(kind: EffectChoiceKind) -> Option<Self> {
        let name = match kind {
            EffectChoiceKind::SacrificeAndDiscardCard => None,
            EffectChoiceKind::SacrificePermanentsAndDiscardNamed { name, .. } => Some(name),
            _ => return None,
        };
        Some(Self::PrintedDiscard {
            name,
            selected: None,
        })
    }

    pub(super) fn origin_object_payment(self) -> Option<(AdditionalCost, Option<ObjectRef>)> {
        match self {
            Self::OriginDiscard(selected)
            | Self::PrintedDiscard {
                name: None,
                selected,
            } => Some((equip_costs::discard_cost(), selected)),
            Self::OriginDiscardNamed { name, selected }
            | Self::PrintedDiscard {
                name: Some(name),
                selected,
            } => Some((
                AdditionalCost {
                    kind: EffectChoiceKind::DiscardNamed(name),
                    ..equip_costs::discard_cost()
                },
                selected,
            )),
            Self::OriginSacrificeCreature(selected) => Some((ORIGIN_CREATURE_SACRIFICE, selected)),
            Self::OriginGraveyardExile { kinds, selected } => Some((
                AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: crate::cards::SacrificeFilter {
                        kinds: u16::from(kinds),
                        ..SacrificeFilter::ANY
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
            Self::OriginDiscardNamed { name, .. } => Self::OriginDiscardNamed {
                name,
                selected: Some(selected),
            },
            Self::PrintedDiscard { name, .. } => Self::PrintedDiscard {
                name,
                selected: Some(selected),
            },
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
    filter: crate::cards::SacrificeFilter::CREATURE,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emerge_mana_value: Option<u64>,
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

    pub(super) fn add_emerge_cost(&mut self, donor: emerge::Donor) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.add_cast_cost_clause(CastCostClause::OriginSacrificeCreature(Some(donor.object)));
        self.cast_costs
            .as_mut()
            .or_rollback("declared costs")
            .emerge_mana_value = Some(donor.mana_value);
    }

    pub(super) fn emerge_payment_reserve(&self) -> Option<ObjectRef> {
        let costs = self.cast_costs.as_ref()?;
        costs.emerge_mana_value?;
        legality_work::rows(&costs.clauses).iter().find_map(|row| {
            if let CastCostClause::OriginSacrificeCreature(selected) = row.clause
                && !row.paid
            {
                selected
            } else {
                None
            }
        })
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
    pub(super) fn ordered_mill(&self) -> bool {
        self.cast_costs.as_ref().is_some_and(|costs| {
            costs
                .clauses
                .iter()
                .any(|row| matches!(row.clause, CastCostClause::Mill(_)))
        })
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
    // Each life payment is distinct, even when the amounts coincide. Starting
    // ordered payments closes the mana window, so keep the mana clause even
    // when the declared life payment is zero.
    pub(super) fn add_life_cost(&mut self, life: u32) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.cast_costs
            .as_mut()
            .or_rollback("declared costs")
            .clauses
            .push(CastCostRow {
                clause: CastCostClause::Life(life),
                paid: false,
            });
    }

    pub(super) fn add_origin_life_cost(&mut self, life: u32) {
        if life != 0 {
            self.add_life_cost(life);
        }
    }
    pub(super) fn lock_target_evidence(&mut self, threshold: u64) {
        self.add_cast_cost_clause(CastCostClause::Mana);
        self.cast_costs
            .as_mut()
            .or_rollback("declared costs")
            .target_mana_value = Some(threshold);
    }
    pub(super) fn add_target_life_costs(&mut self, mut fees: impl Iterator<Item = u32>) {
        let Some(first) = fees.next() else {
            return;
        };
        // Locate the shared mana clause once. Each fee still gets its own
        // slot, including equal amounts, in the original recipient order.
        self.add_life_cost(first);
        let costs = self.cast_costs.as_mut().or_rollback("declared costs");
        costs.clauses.extend(fees.map(|amount| CastCostRow {
            clause: CastCostClause::Life(amount),
            paid: false,
        }));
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
                u32::try_from(self.item.mana_value()).capacity("spell mana value fits life cost"),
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
                || s.kind == EffectChoiceKind::ProcessExiled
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
        if self.nonmana_x()
            || self.selected_modal_material().is_some()
            || self.cost_discount_count().is_some_and(|count| count != 0)
            || self.printed_alternative_payment().is_some()
        {
            self.add_cast_cost_clause(CastCostClause::Mana);
        }
        if self.item.cast.is_some_and(|cast| cast.beheld == Some(true)) {
            let card = self.item.source.or_rollback("cast source").card;
            let clause = if let Some(cost) = card.reveal_hand_subtype_or_pay() {
                CastCostClause::RevealHandSubtype(cost.subtype)
            } else {
                CastCostClause::Behold(card.behold_cast().or_rollback("behold recipe").subtype)
            };
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(clause);
        }
        if self.item.kind == StackKind::Spell
            && ((self
                .item
                .source
                .or_rollback("cost announcement has object source")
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
                    .or_rollback("cost announcement has object source")
                    .card
                    .blight()
                    .or_rollback("blight")
                    .amount,
                selected: None,
            });
        }
        if self.item.cast.is_some_and(|c| c.teamwork == Some(true)) {
            self.add_cast_cost_clause(CastCostClause::Teamwork(
                self.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .card
                    .teamwork()
                    .or_rollback("teamwork")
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
            .map(|(i, _)| CastCostClause::Conspire(u16::try_from(i).capacity("conspire index")))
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
            .map(|(i, _)| CastCostClause::Casualty(u16::try_from(i).capacity("casualty index")))
            .collect();
        for clause in casualty {
            self.add_cast_cost_clause(clause);
        }
        if let Some(discard) =
            self.printed_additional_cost()
                .and_then(|spec| match self.item.kind {
                    StackKind::Spell => CastCostClause::compound_spell_discard(spec.kind),
                    StackKind::ActivatedAbility { .. } => {
                        CastCostClause::activation_discard(spec.kind)
                    }
                    _ => None,
                })
        {
            self.add_cast_cost_clause(CastCostClause::Mana);
            self.add_cast_cost_clause(discard);
        }
        if let StackKind::ActivatedAbility { ability } = self.item.kind
            && !self.activation_cost_route.replaces_printed_cost()
        {
            let cost = self
                .item
                .source
                .or_rollback("activation source")
                .card
                .activation(ability)
                .cost;
            for clause in CastCostClause::activation_mill(cost) {
                self.add_cast_cost_clause(CastCostClause::Mana);
                self.add_cast_cost_clause(clause);
            }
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
                .or_rollback("cost announcement has object source")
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
                    .or_rollback("declared costs")
                    .origin_forage
                    .take()
                    .or_rollback("origin forage selected");
                self.commit_forage(
                    a.item.controller,
                    &selected,
                    self.instant_or_sorcery_colors(&a.item),
                );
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
        let a = self.state.active_announcement_mut();
        a.cast_costs
            .as_mut()
            .or_rollback("declared costs")
            .mana_closed = true;
        self.state.pending = Pending::CastCosts {
            player: a.item.controller,
        };
    }
    pub(super) fn choose_cast_cost(&mut self, index: u16) {
        let mut a = self
            .state
            .announcing
            .take()
            .or_rollback("active announcement");
        let kind =
            a.cast_costs.as_ref().or_rollback("declared costs").clauses[usize::from(index)].clause;
        a.cast_costs.as_mut().or_rollback("declared costs").active = Some(index);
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
                self.state.pending = self.open_mana_clause(&mut a);
                self.state.announcing = Some(a);
            }
            CastCostClause::Mill(_) | CastCostClause::SacrificeSource => {
                let costs = a.cast_costs.as_mut().or_rollback("declared costs");
                costs.clauses[usize::from(index)].paid = true;
                costs.active = None;
                if let CastCostClause::Mill(cards) = kind {
                    self.mill_without_resolution_results(a.item.controller, usize::from(cards));
                } else {
                    let StackKind::ActivatedAbility { ability } = a.item.kind else {
                        unreachable!("source sacrifice is an activation cost")
                    };
                    let source = a.item.source.or_rollback("sacrifice source");
                    self.finish_activation_source_costs(
                        &mut a.item,
                        source.card.activation(ability),
                    );
                }
                self.state.announcing = Some(a);
                self.finish_after_departure_cost();
            }
            CastCostClause::CraftSource => {
                let source = a.item.source.or_rollback("craft has source");
                let view = self.object_view(source.id);
                a.item.source.as_mut().or_rollback("object source").facts =
                    DamageFacts::from_view(&view);
                a.item.source_keywords = view.keywords;
                a.item.source_tapped = view.tapped;
                a.item.source_attachment = view.attached_to;
                a.item.source_attached_player = view.attached_to_player;
                self.refresh_continuous_designations();
                let event = self.move_object_raw(source.id, Zone::Exile);
                self.finish_zone_events_with_craft(
                    std::slice::from_ref(&event),
                    &[],
                    Some(a.item.controller),
                );
                a.item.source_move = Some(Box::new(event.source_movement()));
                let costs = a.cast_costs.as_mut().or_rollback("declared costs");
                costs.clauses[usize::from(index)].paid = true;
                costs.active = None;
                self.state.announcing = Some(a);
                self.finish_announcement();
            }
            CastCostClause::Harmonize(object) => {
                let c = a.cast_costs.as_mut().or_rollback("declared costs");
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
                self.pay_life_for_item(&a.item, i128::from(amount));
                let c = a.cast_costs.as_mut().or_rollback("declared costs");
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
                    a.additional = Some(a.item.source.or_rollback("object source").object);
                    self.state.pending = Pending::PayCosts { player };
                    self.state.announcing = Some(a);
                    self.resume_cast_cost_selection();
                } else {
                    self.state.pending = Pending::AdditionalCost { player };
                    self.state.announcing = Some(a);
                }
            }
            CastCostClause::OriginSacrificeCreature(Some(donor)) => {
                self.state.announcing = Some(a);
                self.pay_origin_object_clause(donor, kind);
            }
            CastCostClause::Escape(_)
            | CastCostClause::OriginDiscard(_)
            | CastCostClause::OriginDiscardNamed { .. }
            | CastCostClause::PrintedDiscard { .. }
            | CastCostClause::OriginSacrificeCreature(_)
            | CastCostClause::OriginGraveyardExile { .. } => {
                self.state.pending = Pending::AdditionalCost {
                    player: a.item.controller,
                };
                self.state.announcing = Some(a);
            }
            CastCostClause::OriginForage => {
                a.cast_costs
                    .as_mut()
                    .or_rollback("declared costs")
                    .origin_forage = Some(Box::new(forage::ForageSelection {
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
                let spec = a.additional_cost().or_rollback("additional cost");
                let p = a.item.controller;
                let selected = a.additional.is_some()
                    || a.additional_group_complete
                    || a.additional_life
                    || a.forage
                        .as_ref()
                        .is_some_and(|selection| selection.complete());
                self.state.announcing = Some(a);
                if spec.kind == EffectChoiceKind::ProcessExiled {
                    self.start_additional_processing(p);
                } else if selected {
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
        let announcement = self.state.active_announcement_mut();
        let actor = announcement.item.controller;
        let costs = announcement
            .cast_costs
            .as_mut()
            .or_rollback("declared costs");
        let active = costs.active.take().or_rollback("active");
        let row = &mut costs.clauses[usize::from(active)];
        row.paid = true;
        row.clause = clause.with_origin_object(object);
        match clause {
            CastCostClause::OriginDiscard(_)
            | CastCostClause::OriginDiscardNamed { .. }
            | CastCostClause::PrintedDiscard { .. } => {
                self.discard_batch(&[object.card], None);
            }
            CastCostClause::OriginSacrificeCreature(_) => {
                let cause_spell_colors =
                    self.instant_or_sorcery_colors(&self.state.active_announcement().item);
                self.sacrifice_payment_batch_caused_by(&[(actor, object.card)], cause_spell_colors);
            }
            CastCostClause::OriginGraveyardExile { .. } => {
                self.move_object_as_exile_cost(object.card, actor);
            }
            _ => unreachable!(),
        }
        self.finish_after_departure_cost();
    }

    pub(super) fn pay_conspire_clause(&mut self, objects: [ObjectRef; 2]) {
        let Pending::ConspirePayment { instance, .. } = self.state.pending else {
            unreachable!()
        };
        let a = self.state.active_announcement_mut();
        let row = &mut a.conspire.as_mut().or_rollback("conspire")[usize::from(instance)];
        row.objects = Some(objects);
        row.paid = true;
        let costs = a.cast_costs.as_mut().or_rollback("declared costs");
        let active = costs.active.take().or_rollback("active");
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
        let a = self.state.active_announcement_mut();
        let row = &mut a.casualty.as_mut().or_rollback("casualty")[usize::from(instance)];
        row.sacrifice = Some(object);
        row.paid = true;
        let costs = a.cast_costs.as_mut().or_rollback("declared costs");
        let active = costs.active.take().or_rollback("active");
        costs.clauses[usize::from(active)].paid = true;
        let player = a.item.controller;
        let cause_spell_colors =
            self.instant_or_sorcery_colors(&self.state.active_announcement().item);
        self.sacrifice_payment_batch_caused_by(&[(player, object.card)], cause_spell_colors);
        self.finish_after_departure_cost();
    }

    fn finish_after_departure_cost(&mut self) {
        self.wait_for_cost_tokens(replacements::ResumeMode::CastCosts);
        if self.state.entry_batch.is_none() && self.state.replacements.is_none() {
            self.finish_announcement();
        }
    }

    pub(super) fn finish_additional_processing(&mut self) {
        let a = self.state.active_announcement_mut();
        let costs = a.cast_costs.as_mut().or_rollback("declared costs");
        let active = costs.active.take().or_rollback("active processor cost");
        let row = &mut costs.clauses[usize::from(active)];
        assert_eq!(row.clause, CastCostClause::Additional);
        row.paid = true;
        a.additional_paid = true;
        self.finish_after_departure_cost();
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn costs_unpaid(a: &Announcement) -> bool {
    a.cast_costs
        .as_ref()
        .is_some_and(|c| c.clauses.iter().any(|r| !r.paid))
}

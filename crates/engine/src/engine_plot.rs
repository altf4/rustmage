//! Plot, foretell and suspend are paid special actions with independent later casts.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

#[derive(Clone, Copy, Default)]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct ForetellPermissions {
    any_turn: bool,
    reduction: u32,
    pub(super) grant: Option<u32>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlottedCard {
    pub object: ObjectRef,
    pub owner: Player,
    pub plotted_turn: u32,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PlotPaymentView {
    pub object: ObjectRef,
    pub source_card: Card,
    pub controller: Player,
    pub cost: ManaCost,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phyrexian_life: Option<std::num::NonZeroU16>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub from_library: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub foretell: bool,
    /// Some for a printed suspend payment made from the hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspend_time: Option<u16>,
    /// Hand-wide grant at the start of the private choice, including when the
    /// selected card itself used intrinsic foretell.
    #[serde(skip)]
    pub(super) hand_foretell_grant: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_symbols: Option<std::num::NonZeroU32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlotPaymentView {
    pub(super) fn purpose(self) -> mana_lots::Purpose {
        if self.foretell {
            mana_lots::Purpose::Foretell
        } else {
            mana_lots::Purpose::Other
        }
    }
    pub(super) fn goal(self) -> FundingGoal {
        FundingGoal {
            actor: self.controller,
            required: self.cost.colored,
            generic: self.cost.generic,
            reserve: None,
            source: None,
        }
    }

    pub(super) fn source_is_current<W: CharacteristicWorld + ?Sized>(self, world: &W) -> bool {
        let object = world.object(self.object.card);
        let source_zone = if self.from_library {
            Zone::Library
        } else {
            Zone::Hand
        };
        world.reference(self.object.card) == self.object
            && object.zone == source_zone
            && object.owner == self.controller
            && object.is_card()
    }

    pub(super) fn can_pay_life<W: CharacteristicWorld + ?Sized>(self, world: &W) -> bool {
        self.phyrexian_life
            .is_none_or(|life| world.life(self.controller) >= i128::from(life.get()))
    }

    pub(super) fn can_complete<W: CharacteristicWorld + ?Sized>(self, world: &W) -> bool {
        self.source_is_current(world) && self.can_pay_life(world)
    }

    fn choose_x(mut self, x: u32) -> Self {
        let symbols = self
            .x_symbols
            .take()
            .or_rollback("variable Plot cost")
            .get();
        self.cost.generic = self
            .cost
            .generic
            .checked_add(symbols.checked_mul(x).or_rollback("legal Plot X"))
            .or_rollback("legal Plot total");
        self
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ForetoldCardView {
    pub serial: u64,
    pub owner: Player,
    pub foretold_turn: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<ObjectRef>,
}

/// Immutable alternative granted to one face while the physical card was in hand.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GrantedForetellCost {
    printed: crate::cards::mana_symbols::PrintedManaCost,
    reduction: u32,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl GrantedForetellCost {
    fn for_face(definition: Card, reduction: u32) -> Option<Self> {
        if definition.is_land() {
            return None;
        }
        let printed = definition.info().mana_cost;
        // CardInfo uses the shared title's front and inset mana strings on some Adventures.
        let mana = printed
            .split_once(" // ")
            .map_or(printed, |(front, _)| front);
        let terms = crate::cards::mana_symbols::granted_cost(definition, mana)?;
        Some(Self {
            printed: terms,
            reduction,
        })
    }

    pub(super) fn x_symbols(&self) -> u32 {
        self.printed.x_symbols
    }

    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.printed.options.len() * std::mem::size_of::<ManaCost>()
    }

    pub(super) fn mana_options(&self, x: Option<u32>) -> impl Iterator<Item = ManaCost> + '_ {
        // CR 702.1b determines X in the alternative before reducing its generic
        // component. Additional costs and taxes are applied to the result.
        let variable = u64::from(self.printed.x_symbols) * u64::from(x.unwrap_or(0));
        self.printed.options.iter().filter_map(move |cost| {
            let total =
                (u64::from(cost.generic) + variable).saturating_sub(u64::from(self.reduction));
            Some(ManaCost {
                generic: u32::try_from(total).ok()?,
                ..*cost
            })
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
type GrantedFaces = Box<[(CastFace, std::sync::Arc<GrantedForetellCost>)]>;

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct ForetoldCard {
    serial: u64,
    pub(super) object: ObjectRef,
    owner: Player,
    foretold_turn: u32,
    granted_faces: Option<GrantedFaces>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct PlotState {
    pub cards: legality_work::Rows<PlottedCard>,
    pub(super) foretold: legality_work::Rows<ForetoldCard>,
    pub payment: Option<PlotPaymentView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PlotState {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.cards.len() * std::mem::size_of::<PlottedCard>()
            + self.foretold.len() * std::mem::size_of::<ForetoldCard>()
            + self
                .foretold
                .iter()
                .flat_map(|row| row.granted_faces.iter().flat_map(|faces| faces.iter()))
                .map(|(_, cost)| {
                    std::mem::size_of::<(CastFace, std::sync::Arc<GrantedForetellCost>)>()
                        + cost.bytes()
                })
                .sum::<usize>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn reduced_plot_cost(&self, actor: Player, cost: ManaCost) -> ManaCost {
        let reduction = self
            .state
            .static_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.on_battlefield(id) && self.state.objects[id as usize].controller == actor
            })
            .flat_map(|id| {
                self.state.objects[id as usize]
                    .card
                    .static_fragments()
                    .filter_map(move |fragment| match *fragment {
                        crate::cards::StaticAbilityFragment::PlotCostReduction(amount)
                            if self.continuous_fragment_available(id, |candidate| {
                                matches!(
                                    candidate,
                                    crate::cards::StaticAbilityFragment::PlotCostReduction(n)
                                        if *n == amount
                                )
                            }) =>
                        {
                            Some(amount)
                        }
                        _ => None,
                    })
            })
            .fold(0u32, u32::saturating_add);
        ManaCost {
            generic: cost.generic.saturating_sub(reduction),
            ..cost
        }
    }
    pub(super) fn plot_payment(&self) -> Option<&PlotPaymentView> {
        self.state.plot.as_ref().and_then(|p| p.payment.as_ref())
    }
    pub(super) fn plot_can_fund(&self, actor: Player, cost: ManaCost) -> bool {
        self.can_fund(FundingGoal {
            actor,
            required: cost.colored,
            generic: cost.generic,
            reserve: None,
            source: None,
        })
    }
    pub(super) fn suspend_request(
        &self,
        actor: Player,
        object: ObjectRef,
        spec: crate::cards::SuspendCost,
    ) -> PlotPaymentView {
        PlotPaymentView {
            object,
            source_card: self.state.objects[object.card as usize].card,
            controller: actor,
            cost: spec.cost,
            phyrexian_life: None,
            from_library: false,
            foretell: false,
            suspend_time: Some(spec.time),
            hand_foretell_grant: None,
            x_symbols: None,
        }
    }

    pub(super) fn begin_suspend(&mut self, actor: Player, object: ObjectRef) {
        let spec = self.state.objects[object.card as usize]
            .card
            .suspend_cost()
            .or_rollback("printed suspend cost");
        self.start_plot_payment(self.suspend_request(actor, object, spec));
    }

    pub(super) fn begin_plot(&mut self, actor: Player, card: CardId) {
        self.start_plot_payment(PlotPaymentView {
            object: self.object_ref(card),
            source_card: self.state.objects[card as usize].card,
            controller: actor,
            cost: self.reduced_plot_cost(
                actor,
                self.state.objects[card as usize]
                    .card
                    .plot_cost()
                    .or_rollback("plot cost"),
            ),
            phyrexian_life: None,
            from_library: false,
            foretell: false,
            suspend_time: None,
            hand_foretell_grant: None,
            x_symbols: None,
        });
    }

    pub(super) fn can_plot_library_top(&self, actor: Player) -> bool {
        self.state.static_sources.iter().copied().any(|source| {
            self.state.objects[source as usize].controller == actor
                && self.active_rule_fragment(source, |fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::PlotFromLibraryTop
                    )
                })
        })
    }

    pub(super) fn visit_library_top_plots(
        &self,
        actor: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(id) = self.top_library_card(actor) else {
            return false;
        };
        let source = &self.state.objects[id as usize];
        if !source.is_card() || !self.can_plot_library_top(actor) || source.card.is_land() {
            return false;
        }
        let object = self.object_ref(id);
        let mut visit = |cost, life, x_symbols| {
            let phyrexian_life = std::num::NonZeroU16::new(life);
            self.plot_payment_fundable(PlotPaymentView {
                object,
                source_card: source.card,
                controller: actor,
                cost,
                phyrexian_life,
                from_library: true,
                foretell: false,
                suspend_time: None,
                hand_foretell_grant: None,
                x_symbols,
            }) && emit(Action::AnnounceLibraryTopPlot {
                object,
                cost,
                phyrexian_life,
                x_symbols,
            })
        };
        let intrinsic = source.card.plot_cost();
        if intrinsic.is_some_and(|cost| visit(cost, 0, None)) {
            return true;
        }
        let mana_cost = source.card.info().mana_cost;
        // Split cards (including Rooms) have both mana costs in the library
        // (CR 709.4b). Other multi-part cards use only their main face.
        let combined;
        let mana_cost = match mana_cost.split_once(" // ") {
            Some((left, right))
                if source.card.split_faces().is_some() || source.card.room().is_some() =>
            {
                combined = format!("{left}{right}");
                combined.as_str()
            }
            Some((front, _)) => front,
            None => mana_cost,
        };
        let Some(printed) = crate::cards::mana_symbols::granted_cost(source.card, mana_cost) else {
            // A nonexistent mana cost is unpayable, unlike an explicit {0}.
            return false;
        };
        let x_symbols = std::num::NonZeroU32::new(printed.x_symbols);
        let mut offer = |cost, life| {
            (life != 0 || x_symbols.is_some() || intrinsic != Some(cost))
                && visit(cost, life, x_symbols)
        };
        printed.options.into_iter().any(|base| {
            if !source.card.has_phyrexian_spell_cost() {
                return offer(base, 0);
            }
            crate::cards::mana_symbols::phyrexian_payment_options(
                base,
                source.card.phyrexian_spell_symbols(),
            )
            .into_iter()
            .any(|(cost, life)| offer(cost, life))
        })
    }

    pub(super) fn begin_library_top_plot(
        &mut self,
        actor: Player,
        object: ObjectRef,
        cost: ManaCost,
        phyrexian_life: Option<std::num::NonZeroU16>,
        x_symbols: Option<std::num::NonZeroU32>,
    ) {
        self.start_plot_payment(PlotPaymentView {
            object,
            source_card: self.state.objects[object.card as usize].card,
            controller: actor,
            cost,
            phyrexian_life,
            from_library: true,
            foretell: false,
            suspend_time: None,
            hand_foretell_grant: None,
            x_symbols,
        });
    }

    fn start_plot_payment(&mut self, payment: PlotPaymentView) {
        let player = payment.controller;
        self.state.plot.get_or_insert_with(Default::default).payment = Some(payment);
        self.state.pending = if payment.x_symbols.is_some() {
            Pending::PlotX { player }
        } else {
            Pending::PlotPayment { player }
        };
        self.state.passes = 0;
    }

    pub(super) fn plot_x_choice(&self) -> Option<XChoiceView> {
        let request = *self.plot_payment()?;
        let symbols = request.x_symbols?.get();
        let mut minimum = 0;
        let mut maximum = (u32::MAX - request.cost.generic) / symbols;
        while minimum < maximum {
            let midpoint = minimum + (maximum - minimum).div_ceil(2);
            if self.plot_payment_fundable(request.choose_x(midpoint)) {
                minimum = midpoint;
            } else {
                maximum = midpoint - 1;
            }
        }
        Some(XChoiceView {
            alternating: Vec::new(),
            card: request.object,
            intervals: vec![XInterval {
                minimum: 0,
                maximum,
            }],
        })
    }

    pub(super) fn choose_plot_x(&mut self, value: u32) {
        let request = self
            .state
            .plot
            .as_mut()
            .or_rollback("plot")
            .payment
            .as_mut()
            .or_rollback("payment");
        *request = request.choose_x(value);
        self.state.pending = Pending::PlotPayment {
            player: request.controller,
        };
    }

    pub(super) fn finish_plot(&mut self, payment: Mana) {
        let pending = self
            .state
            .plot
            .as_mut()
            .or_rollback("plot")
            .payment
            .take()
            .or_rollback("payment");
        self.spend_mana_for(pending.controller, payment, pending.purpose());
        if let Some(time) = pending.suspend_time {
            // A counter replacement may pause with a choice. Restore the
            // priority continuation before staging the initial placement.
            self.clear_empty_plot_state();
            self.state.pending = Pending::Priority;
            self.state.priority = pending.controller;
            self.state.passes = 0;
            self.exile_with_suspend(pending.object.card, time, replacements::ResumeMode::Pending);
            return;
        }
        if pending.foretell {
            self.foretell(pending);
        } else {
            let event = self.move_object(pending.object.card, Zone::Exile);
            self.commit_plotted_move(&event);
            // Exile the plotted card before paying life so a replacement
            // such as Ashiok cannot exile it to pay the same cost twice.
            if let Some(life) = pending.phyrexian_life {
                self.pay_life(pending.controller, i128::from(life.get()));
            }
        }
        self.clear_empty_plot_state();
        self.state.pending = Pending::Priority;
        self.state.priority = pending.controller;
        self.state.passes = 0;
    }
    pub(super) fn exile_target_spell_plotted(&mut self, item: &SpellView) {
        let source = item.targets.iter().find_map(|target| {
            let spell = self.bound_stack_item(target)?;
            spell.source.filter(|source| {
                spell.kind == StackKind::Spell
                    && self.state.objects[source.id as usize].zone == Zone::Stack
                    && self.object_ref(source.id) == source.object
            })
        });
        if let Some(source) = source {
            let event = self.move_object(source.id, Zone::Exile);
            self.commit_plotted_move(&event);
        }
    }

    pub(super) fn grant_cast_plot_on_resolution(&mut self, item: &SpellView) {
        let Some(spell) = self.live_cast_spell(item) else {
            return;
        };
        if !self.state.objects[spell.card as usize].is_card() {
            return;
        }
        let marks = &mut self.state.zone_rules.get_or_insert_default().plot_spells;
        if !marks.contains(&spell) {
            marks.push(spell);
        }
    }

    pub(super) fn commit_plotted_move(&mut self, event: &ZoneChange) {
        if event.moved && event.destination == Zone::Exile && event.was_card {
            self.remember_plotted(event.before.owner, event.after);
        }
    }

    pub(super) fn remember_plotted(&mut self, owner: Player, object: ObjectRef) {
        let card = &self.state.objects[object.card as usize];
        if self.object_ref(object.card) != object
            || card.zone != Zone::Exile
            || !card.is_card()
            || card.owner != owner
        {
            return;
        }
        let cards = &mut self.state.plot.get_or_insert_with(Default::default).cards;
        let plotted = PlottedCard {
            object,
            owner,
            plotted_turn: self.state.turn,
        };
        match cards.binary_search_by_key(&object.card, |entry| entry.object.card) {
            Ok(index) if cards[index].object == object => return,
            Ok(index) => cards[index] = plotted,
            Err(index) => {
                cards
                    .try_reserve(1)
                    .capacity("plotted permission allocation exhausted");
                cards.insert(index, plotted);
            }
        }
        let source = self.object_view(object.card);
        for (index, ability) in source.trigger_templates() {
            if ability.condition.event() == TriggerCondition::SelfBecomesPlotted {
                self.queue_trigger(&source, index);
            }
        }
    }
    pub(super) fn remove_plot_and_foretell(&mut self, object: ObjectRef) {
        if let Some(state) = &mut self.state.plot {
            state.cards.retain(|card| card.object != object);
            state.foretold.retain(|card| card.object != object);
        }
        self.clear_empty_plot_state();
    }
    fn clear_empty_plot_state(&mut self) {
        if self.state.plot.as_ref().is_some_and(|state| {
            state.cards.is_empty() && state.foretold.is_empty() && state.payment.is_none()
        }) {
            self.state.plot = None;
        }
    }

    pub(super) fn foretell_permissions_in<W: CharacteristicWorld + ?Sized>(
        world: &W,
        actor: Player,
    ) -> ForetellPermissions {
        let mut permissions = ForetellPermissions::default();
        for &id in world.static_sources() {
            let source = world.object(id);
            if source.zone != Zone::Battlefield || source.controller != actor {
                continue;
            }
            for fragment in world.definition(id).static_fragments() {
                match *fragment {
                    StaticAbilityFragment::ForetellAnyTurnWithReduction(amount)
                        if world.fragment_available(id, |f| matches!(f, StaticAbilityFragment::ForetellAnyTurnWithReduction(n) if *n == amount)) => {
                        permissions.any_turn = true;
                        permissions.reduction = permissions.reduction.saturating_add(amount);
                    }
                    StaticAbilityFragment::HandNonlandsGainForetell { generic_reduction }
                        if world.fragment_available(id, |f| matches!(f, StaticAbilityFragment::HandNonlandsGainForetell { generic_reduction: n } if *n == generic_reduction)) => {
                        // Each provider grants only to a card that lacks foretell.
                        permissions.grant.get_or_insert(generic_reduction);
                    }
                    _ => {}
                }
            }
        }
        permissions
    }

    fn foretell_request(
        &self,
        actor: Player,
        object: ObjectRef,
        permissions: ForetellPermissions,
    ) -> PlotPaymentView {
        PlotPaymentView {
            object,
            source_card: self.state.objects[object.card as usize].card,
            controller: actor,
            cost: ManaCost {
                colored: [0; 6],
                generic: 2u32.saturating_sub(permissions.reduction),
            },
            phyrexian_life: None,
            from_library: false,
            foretell: true,
            suspend_time: None,
            hand_foretell_grant: permissions.grant,
            x_symbols: None,
        }
    }

    pub(super) fn visit_foretell(
        &self,
        actor: Player,
        card: CardId,
        permissions: ForetellPermissions,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let candidate = &self.state.objects[card as usize];
        if (actor != self.state.active && !permissions.any_turn)
            || candidate.zone != Zone::Hand
            || candidate.owner != actor
            || !candidate.is_card()
            || (candidate.card.foretell_cost().is_none()
                && (candidate.card.is_land() || permissions.grant.is_none()))
        {
            return false;
        }
        let object = self.object_ref(card);
        self.plot_payment_fundable(self.foretell_request(actor, object, permissions))
            && emit(Action::AnnounceForetell { object })
    }

    pub(super) fn begin_foretell(&mut self, actor: Player, object: ObjectRef) {
        self.start_plot_payment(self.foretell_request(
            actor,
            object,
            Self::foretell_permissions_in(self, actor),
        ));
    }

    fn foretell(&mut self, request: PlotPaymentView) {
        self.obscure_private_hand_selection_matching(request.controller, |card| {
            card.foretell_cost().is_some()
                || (request.hand_foretell_grant.is_some() && !card.is_land())
        });
        let event = self.move_object_raw(request.object.card, Zone::Exile);
        if event.moved && event.destination == Zone::Exile && event.was_card {
            self.remember_face_down_exile(event.after, 1 << request.controller.index(), None);
            let serial = self.next_role_timestamp();
            self.state
                .plot
                .as_mut()
                .or_rollback("plot")
                .foretold
                .push(ForetoldCard {
                    serial,
                    object: event.after,
                    owner: request.controller,
                    foretold_turn: self.state.turn,
                    granted_faces: request
                        .hand_foretell_grant
                        .filter(|_| request.source_card.foretell_cost().is_none())
                        .map(|reduction| {
                            CastFace::choices(request.source_card)
                                .filter_map(|face| {
                                    let definition = face.definition(request.source_card)?;
                                    let cost =
                                        GrantedForetellCost::for_face(definition, reduction)?;
                                    Some((face, std::sync::Arc::new(cost)))
                                })
                                .collect()
                        }),
                });
            for (source, grant) in self.indexed_trigger_sources(&self.state.step_sources) {
                if source.controller != request.controller {
                    continue;
                }
                for (index, ability) in source.trigger_templates_from(grant.as_ref()) {
                    if ability.condition.event() == TriggerCondition::YouForetell {
                        self.queue_trigger_from(&source, index, grant.map(Box::new));
                    }
                }
            }
        }
        self.finish_zone_events(std::slice::from_ref(&event), &[]);
    }

    pub(super) fn foretold_count_in<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        owner: Player,
    ) -> i128 {
        self.state.plot.as_ref().map_or(0, |state| {
            state
                .foretold
                .iter()
                .filter(|card| {
                    card.owner == owner
                        && world.reference(card.object.card) == card.object
                        && world.object(card.object.card).zone == Zone::Exile
                })
                .count() as i128
        })
    }

    /// The marker either grants this particular face, or preserves intrinsic
    /// foretell. Absence of both means this face has no casting permission.
    pub(super) fn foretold_face_cost(
        &self,
        object: ObjectRef,
        face: CastFace,
        definition: Card,
    ) -> Option<Option<std::sync::Arc<GrantedForetellCost>>> {
        let row = ability_evaluation::foretold(self, object)?;
        match &row.granted_faces {
            Some(faces) => faces
                .iter()
                .find(|(choice, _)| *choice == face)
                .map(|(_, cost)| Some(cost.clone())),
            None => (!definition.is_land() && definition.foretell_cost().is_some()).then_some(None),
        }
    }

    pub(super) fn is_foretold(&self, object: ObjectRef) -> bool {
        ability_evaluation::foretold(self, object).is_some()
    }

    pub(super) fn foretold_cards(&self, viewer: Player) -> Vec<ForetoldCardView> {
        self.state.plot.as_ref().map_or_else(Vec::new, |state| {
            state
                .foretold
                .iter()
                .map(|card| ForetoldCardView {
                    serial: card.serial,
                    owner: card.owner,
                    foretold_turn: card.foretold_turn,
                    object: self
                        .can_view_hideaway(viewer, card.object)
                        .then_some(card.object),
                })
                .collect()
        })
    }

    pub(super) fn visit_foretold_casts(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = self.object_ref(card);
        if !ability_evaluation::foretold(self, object)
            .is_some_and(|row| row.owner == actor && self.state.turn > row.foretold_turn)
        {
            return false;
        }
        CastFace::choices(self.state.objects[card as usize].card).any(|face| {
            [false, true].into_iter().any(|flash_surcharge| {
                self.permitted_cast_available(
                    actor,
                    card,
                    CastMethod::Foretell,
                    face,
                    sorcery,
                    flash_surcharge,
                ) && emit(Action::AnnounceForetold {
                    object,
                    face,
                    flash_surcharge,
                })
            })
        })
    }

    pub(super) fn configure_foretold_cast(
        item: &mut SpellView,
        flash_surcharge: bool,
        granted: bool,
    ) {
        let cast = item.cast.as_mut().or_rollback("foretold spell");
        cast.method = CastMethod::Foretell;
        cast.flash_surcharge = flash_surcharge;
        cast.spend_any_mana = false;
        cast.exile_on_graveyard = false;
        cast.stash_origin = false;
        let definition = item.source.or_rollback("foretold spell source").card;
        if !granted && definition.foretell_x_symbols() == 0 && definition.x_symbols() > 0 {
            item.x = Some(0);
        }
    }
    pub(super) fn has_plotted_permission(&self, actor: Player, card: CardId) -> bool {
        let Some(plotted) = ability_evaluation::plotted(self, card) else {
            return false;
        };
        let object = &self.state.objects[card as usize];
        object.is_card()
            && object.card.is_supported()
            && plotted.owner == actor
            && plotted.object == self.object_ref(card)
            && object.zone == Zone::Exile
            && object.owner == actor
            && self.state.turn > plotted.plotted_turn
    }

    pub(super) fn visit_plotted_casts(
        &self,
        actor: Player,
        card: CardId,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        CastFace::choices(self.state.objects[card as usize].card).any(|face| {
            self.permitted_cast_available(actor, card, CastMethod::Plot, face, true, false)
                && emit(if face == CastFace::Normal {
                    Action::AnnouncePlotted { card }
                } else {
                    Action::AnnouncePlottedFace { card, face }
                })
        })
    }
}

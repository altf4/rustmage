//! A single owned forage operation, shared by costs and resolving programs.
use super::*;
pub use rustmage_actions::ForageRoute;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ForageSelection {
    pub route: Option<ForageRoute>,
    pub selected: legality_work::Rows<ObjectRef>,
    pub skip_to: usize,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ForageSelection {
    fn declared(route: ForageRoute) -> Box<Self> {
        Box::new(Self {
            route: Some(route),
            selected: Default::default(),
            skip_to: 0,
        })
    }

    pub fn complete(&self) -> bool {
        match self.route {
            Some(ForageRoute::Black) => true,
            Some(ForageRoute::Food) => self.selected.len() == 1,
            Some(ForageRoute::ExileThree) => self.selected.len() == 3,
            None => false,
        }
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.selected.len() * std::mem::size_of::<ObjectRef>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct ForageView {
    pub player: Player,
    pub optional: bool,
    pub paid: bool,
    pub routes: Vec<ForageRoute>,
    pub route: Option<ForageRoute>,
    pub selected: Vec<ObjectRef>,
    pub candidates: Vec<ObjectRef>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn is_forage_cost(spec: AdditionalCost) -> bool {
    matches!(
        spec.kind,
        EffectChoiceKind::Forage | EffectChoiceKind::ForageOrBlack
    )
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    /// Before the player chooses a forage method, price each permitted
    /// declaration with the other costs and discounts of that same spell.
    pub(super) fn undeclared_forage_fundable(
        &self,
        mut fundable: impl FnMut(&Self) -> bool,
    ) -> Option<bool> {
        if self.forage.is_some() {
            return None;
        }
        let spec = self
            .additional_cost()
            .filter(|spec| is_forage_cost(*spec))?;
        let mut proposal = self.clone();
        Some(
            [
                ForageRoute::Food,
                ForageRoute::ExileThree,
                ForageRoute::Black,
            ]
            .into_iter()
            .any(|route| {
                if route == ForageRoute::Black && spec.kind != EffectChoiceKind::ForageOrBlack {
                    return false;
                }
                proposal.forage = Some(ForageSelection::declared(route));
                fundable(&proposal)
            }),
        )
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn food_cost() -> AdditionalCost {
    AdditionalCost {
        kind: EffectChoiceKind::Sacrifice,
        filter: SacrificeFilter {
            artifact_enchantment_or_token: false,
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 0,
            nonland: false,
            other: false,
            tokens: None,
            subtype: Some("Food"),
        },
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait ForageCost: Sized {
    const MANA_COST_ROUTES: [Self; 2];
    fn mana_cost(self) -> Option<(AdditionalCost, usize)>;
}
impl ForageCost for ForageRoute {
    const MANA_COST_ROUTES: [Self; 2] = [Self::ExileThree, Self::Food];

    fn mana_cost(self) -> Option<(AdditionalCost, usize)> {
        match self {
            Self::ExileThree => Some((
                AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyard,
                    filter: SacrificeFilter {
                        subtype: None,
                        ..food_cost().filter
                    },
                },
                3,
            )),
            Self::Food => Some((food_cost(), 1)),
            Self::Black => None,
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn food_sacrifice_triggers(
        &mut self,
        events: &[ZoneChange],
        sources: &[ObjectView],
    ) {
        if sources.is_empty() {
            return;
        }
        let mut foods = [Vec::new(), Vec::new()];
        for event in events {
            if let Some(player) = event.sacrificed_by
                && event.moved
                && event.before.has_subtype("Food")
            {
                foods[player.index()].push(event);
            }
        }
        for source in sources {
            let matching = &foods[source.controller.index()];
            if matching.is_empty() {
                continue;
            }
            for (index, a) in source.trigger_templates() {
                if a.condition.event() == TriggerCondition::FoodsSacrificed
                    && self.queue_trigger(source, index)
                {
                    self.state
                        .pending_trigger_mut()
                        .refer_zone_events(matching.iter().copied());
                }
            }
        }
    }

    fn forage_selection(&self) -> &ForageSelection {
        if let Some(a) = &self.state.announcing {
            a.cast_costs
                .as_ref()
                .and_then(|costs| costs.origin_forage.as_deref())
                .or(a.forage.as_deref())
                .or_rollback("forage declaration")
        } else {
            self.state
                .active_resolution()
                .forage
                .as_deref()
                .or_rollback("forage continuation")
        }
    }
    fn forage_selection_mut(&mut self) -> &mut ForageSelection {
        if let Some(a) = &mut self.state.announcing {
            a.cast_costs
                .as_mut()
                .and_then(|costs| costs.origin_forage.as_deref_mut())
                .or(a.forage.as_deref_mut())
                .or_rollback("forage declaration")
        } else {
            self.state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .forage
                .as_deref_mut()
                .or_rollback("forage")
        }
    }
    pub(super) fn announcement_reserve(
        &self,
        a: &Announcement,
    ) -> Option<(ObjectRef, AdditionalCost)> {
        if let Some(reserve) = a.item.attached_activation_reserve() {
            return Some(reserve);
        }
        // A paid additional component is an owned result, not a reservation on
        // its former incarnation. Ordered routes may pay it before their mana.
        if a.additional_paid {
            return None;
        }
        if let Some(f) = &a.forage
            && f.route == Some(ForageRoute::Food)
        {
            return f.selected.first().copied().map(|r| (r, food_cost()));
        }
        if a.additional_cost()
            .is_some_and(|s| s.kind.counter_requirement(None).is_some())
        {
            return None;
        }
        a.additional.map(|r| {
            let spec = a.additional_cost().or_rollback("additional cost");
            let spec = if spec.kind.alternative_object_payment().is_some() {
                spec.in_zone(self.state.objects[r.card as usize].zone)
            } else {
                spec
            };
            (r, spec)
        })
    }
    fn forage_graveyard_count(&self, player: Player) -> usize {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|&(id, o)| {
                o.zone == Zone::Graveyard
                    && o.owner == player
                    && o.is_card()
                    && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                        self,
                        id as CardId,
                    )
            })
            .take(3)
            .count()
    }
    pub(super) fn forage_cost_fundable(
        &self,
        goal: FundingGoal,
        spec: AdditionalCost,
        route: Option<ForageRoute>,
    ) -> bool {
        let purpose = self.funding_purpose(&goal);
        self.forage_cost_fundable_for(goal, spec, route, purpose)
    }
    pub(super) fn forage_cost_fundable_for(
        &self,
        goal: FundingGoal,
        spec: AdditionalCost,
        route: Option<ForageRoute>,
        purpose: mana_lots::Purpose,
    ) -> bool {
        if let Some(result) = self.preview_optional_cast_costs(
            goal.clone(),
            purpose,
            ObjectRef {
                card: CardId::MAX,
                generation: 0,
            },
            Some(spec),
            route,
            &[],
            false,
            &[],
            &[],
        ) {
            return result;
        }
        if route.is_none_or(|r| r == ForageRoute::ExileThree)
            && self.forage_graveyard_count(goal.actor) >= 3
            && self.can_fund_for(goal.clone(), purpose)
        {
            return true;
        }
        if route.is_none_or(|r| r == ForageRoute::Food)
            && self.state.objects.iter().enumerate().any(|(id, _)| {
                let r = self.object_ref(id as CardId);
                self.additional_candidate(
                    food_cost(),
                    goal.actor,
                    goal.source.as_ref().map_or(r, |s| s.0),
                    r,
                ) && self.can_fund_for(
                    FundingGoal {
                        reserve: Some((r, food_cost())),
                        ..goal.clone()
                    },
                    purpose,
                )
            })
        {
            return true;
        }
        if spec.kind == EffectChoiceKind::ForageOrBlack
            && route.is_none_or(|r| r == ForageRoute::Black)
        {
            let mut black = goal;
            black.required[2] = black.required[2]
                .checked_add(1)
                .capacity("forage alternative mana cost exhausted");
            return self.can_fund_for(black, purpose);
        }
        false
    }
    fn forage_route_available(&self, route: ForageRoute) -> bool {
        let Some(p) = self.semantic_actor() else {
            return false;
        };
        if let Some(a) = &self.state.announcing {
            if a.cast_costs
                .as_ref()
                .is_some_and(|costs| costs.paying_origin_forage())
            {
                if route == ForageRoute::Black {
                    return false;
                }
                let mut proposal = a.clone();
                match match proposal.cast_costs.as_mut() {
                    Some(value) => value,
                    None => return false,
                }
                .origin_forage
                .as_mut()
                {
                    Some(value) => value,
                    None => return false,
                }
                .route = Some(route);
                return self.cast_cost_world(&proposal).cost_completion();
            }
            if matches!(self.state.pending, Pending::ForageMethod { .. })
                && (a.has_ordered_origin_payment()
                    || a.has_ordered_life_cost()
                    || a.item.cast.is_some_and(|cast| cast.method.is_harmonize()))
            {
                if route == ForageRoute::Black
                    && match a.additional_cost() {
                        Some(value) => value,
                        None => return false,
                    }
                    .kind
                        != EffectChoiceKind::ForageOrBlack
                {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.forage = Some(ForageSelection::declared(route));
                if let Some(cost) = proposal.cost {
                    return self.announcement_cost_fundable(&proposal, cost);
                }
                return proposal
                    .cost_options()
                    .any(|cost| self.announcement_cost_fundable(&proposal, cost));
            }
            if a.production.is_some()
                && a.additional_cost()
                    .is_some_and(|spec| spec.kind == EffectChoiceKind::Forage)
            {
                if route == ForageRoute::Black {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.forage = Some(Box::new(ForageSelection {
                    route: Some(route),
                    selected: Default::default(),
                    skip_to: 0,
                }));
                return proposal
                    .untargeted_activation_totals()
                    .into_iter()
                    .flatten()
                    .any(|total| {
                        proposal.total_cost = Some(total);
                        self.activation_total_fundable(&proposal)
                    });
            }
            if a.item.kind == StackKind::Spell
                && a.total_cost.is_none()
                && self.announcement_requires_target_payment(a)
            {
                if route == ForageRoute::Black
                    && match a.additional_cost() {
                        Some(value) => value,
                        None => return false,
                    }
                    .kind
                        != EffectChoiceKind::ForageOrBlack
                {
                    return false;
                }
                let mut proposal = a.clone();
                proposal.forage = Some(Box::new(ForageSelection {
                    route: Some(route),
                    selected: Default::default(),
                    skip_to: 0,
                }));
                return self.announcement_target_fundable(&proposal, None, None, None, None, false);
            }
            let mut goal = self.funding_goal(a);
            // The current total already includes the black choice after declaration.
            if a.forage
                .as_ref()
                .is_some_and(|f| f.route == Some(ForageRoute::Black))
            {
                goal.required[2] -= 1;
            }
            return self.forage_cost_fundable(
                goal,
                match a.additional_cost() {
                    Some(value) => value,
                    None => return false,
                },
                Some(route),
            );
        }
        match route {
            ForageRoute::Black => false,
            ForageRoute::ExileThree => self.forage_graveyard_count(p) >= 3,
            ForageRoute::Food => self.state.objects.iter().enumerate().any(|(id, _)| {
                self.resolution_payment_candidate(
                    food_cost(),
                    p,
                    self.object_ref(id as CardId),
                    self.object_ref(id as CardId),
                )
            }),
        }
    }
    fn forage_candidate(&self, r: ObjectRef) -> bool {
        #[cfg(feature = "test-support")]
        legality_work::choice_check();
        let Some(o) = self.state.objects.get(r.card as usize) else {
            return false;
        };
        let f = self.forage_selection();
        let Some(p) = self.semantic_actor() else {
            return false;
        };
        if self.object_ref(r.card) != r || legality_work::rows(&f.selected).contains(&r) {
            return false;
        }
        if let Some(a) = &self.state.announcing
            && a.production.is_some()
            && a.additional_cost()
                .is_some_and(|spec| spec.kind == EffectChoiceKind::Forage)
        {
            let Some((cost, count)) = f.route.and_then(ForageRoute::mana_cost) else {
                return false;
            };
            let source = match a.item.source {
                Some(value) => value,
                None => return false,
            }
            .object;
            if f.selected.len() >= count
                || !self.additional_candidate_for_funding(cost, p, source, r)
            {
                return false;
            }
            let mut proposal = a.clone();
            match proposal.forage.as_mut() {
                Some(value) => value,
                None => return false,
            }
            .selected
            .push(r);
            return self.activation_total_fundable(&proposal);
        }
        let can_exile = || {
            o.zone == Zone::Graveyard
                && o.owner == p
                && o.is_card()
                && !ability_world::CharacteristicWorld::graveyard_exile_prohibited(self, r.card)
        };
        if self.cast_costs_mana_paid() {
            let valid = match f.route {
                Some(ForageRoute::ExileThree) => can_exile(),
                Some(ForageRoute::Food) => self.additional_candidate(food_cost(), p, r, r),
                _ => false,
            };
            if !valid {
                return false;
            }
            let mut selected = f.selected.clone();
            selected.push(r);
            return self.cast_cost_group_fundable(&selected, false);
        }
        match f.route {
            Some(ForageRoute::ExileThree) => can_exile(),
            Some(ForageRoute::Food) => {
                if let Some(a) = &self.state.announcing {
                    self.additional_candidate(food_cost(), p, r, r)
                        && self.can_fund_for(
                            FundingGoal {
                                reserve: Some((r, food_cost())),
                                ..self.funding_goal(a)
                            },
                            self.purpose_for_item(&a.item),
                        )
                } else {
                    self.resolution_payment_candidate(food_cost(), p, r, r)
                }
            }
            _ => false,
        }
    }
    pub(super) fn visit_forage_actions(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if self.state.announcing.is_none() && emit(Action::DeclineForage) {
            return true;
        }
        let method = matches!(self.state.pending, Pending::ForageMethod { .. });
        if method || self.forage_selection().route.is_none() {
            for route in [
                ForageRoute::ExileThree,
                ForageRoute::Food,
                ForageRoute::Black,
            ] {
                if proposed.is_none_or(
                    |a| matches!(a,Action::ChooseForageRoute {route:wanted} if *wanted==route),
                ) && self.forage_route_available(route)
                    && emit(Action::ChooseForageRoute { route })
                {
                    return true;
                }
            }
        } else {
            for id in 0..self.state.objects.len() {
                let object = self.object_ref(id as CardId);
                if proposed.is_some_and(
                    |a| !matches!(a, Action::ChooseForage {object:wanted} if *wanted == object),
                ) {
                    continue;
                }
                if self.forage_candidate(object) && emit(Action::ChooseForage { object }) {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn choose_forage_route(&mut self, route: ForageRoute) {
        if matches!(self.state.pending, Pending::ForageMethod { .. }) {
            self.state.active_announcement_mut().forage = Some(ForageSelection::declared(route));
            self.continue_announcement_choices(false);
        } else {
            self.forage_selection_mut().route = Some(route);
        }
    }
    pub(super) fn choose_forage(&mut self, object: ObjectRef) {
        self.forage_selection_mut().selected.push(object);
        if !self.forage_selection().complete() {
            return;
        }
        if self.state.announcing.is_some() {
            self.state.pending = Pending::PayCosts {
                player: self.semantic_actor().or_rollback("semantic actor"),
            };
            self.resume_cast_cost_selection();
        } else {
            let selection = self
                .state
                .resolving
                .as_mut()
                .or_rollback("active resolution")
                .forage
                .take()
                .or_rollback("forage");
            self.commit_forage(
                self.semantic_actor().or_rollback("semantic actor"),
                &selection,
                self.resolving_white_spell_causes_life_gain(),
            );
            self.run_program();
        }
    }
    pub(super) fn decline_forage(&mut self) {
        let r = self.state.active_resolution_mut();
        let selection = r.forage.take().or_rollback("forage");
        r.pc = selection.skip_to;
        self.run_program();
    }
    pub(super) fn start_resolution_forage(&mut self, skip: usize) {
        let r = self.state.active_resolution_mut();
        let skip_to = r.pc.checked_add(skip).or_rollback("forage program offset");
        assert!(skip_to <= r.program.len());
        let player = r.item.controller;
        r.forage = Some(Box::new(ForageSelection {
            route: None,
            selected: Default::default(),
            skip_to,
        }));
        self.state.pending = Pending::Forage { player };
    }
    pub(super) fn commit_forage(
        &mut self,
        player: Player,
        selection: &ForageSelection,
        from_white_spell: bool,
    ) {
        assert!(selection.complete());
        for &r in &selection.selected {
            assert_eq!(self.object_ref(r.card), r);
            let o = &self.state.objects[r.card as usize];
            if selection.route == Some(ForageRoute::Food) {
                assert_eq!(o.controller, player);
            } else {
                assert_eq!(o.owner, player);
            }
            assert_eq!(
                o.zone,
                if selection.route == Some(ForageRoute::Food) {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
        match selection.route.or_rollback("route") {
            ForageRoute::Food => self.sacrifice_payment_batch_caused_by(
                &[(player, selection.selected[0].card)],
                from_white_spell,
            ),
            ForageRoute::ExileThree => {
                let ids: Vec<_> = selection.selected.iter().map(|r| r.card).collect();
                let events = self.move_objects_raw(&ids, Zone::Exile);
                self.finish_zone_events(&events, &[]);
            }
            ForageRoute::Black => unreachable!(),
        }
        let sources: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(id, o)| {
                o.zone == Zone::Battlefield
                    && o.controller == player
                    && self.has_trigger(*id as CardId, |a| {
                        a.condition.event() == TriggerCondition::Foraged
                    })
            })
            .map(|(id, _)| self.object_view(id as CardId))
            .collect();
        for source in sources {
            for (index, a) in source.trigger_templates() {
                if a.condition.event() == TriggerCondition::Foraged {
                    self.queue_trigger(&source, index);
                }
            }
        }
    }
    pub(super) fn forage_view(&self, viewer: Player, rows: &[Action]) -> Option<ForageView> {
        let viewer = self.choice_information_player(viewer);
        let player = self
            .state
            .announcing
            .as_ref()
            .map(|a| a.item.controller)
            .or_else(|| self.state.resolving.as_ref().map(|r| r.item.controller))?;
        if self.semantic_actor() != Some(viewer) || viewer != player {
            return None;
        }
        let method = matches!(self.state.pending, Pending::ForageMethod { .. });
        let choosing = matches!(self.state.pending, Pending::Forage { .. });
        let selection = self
            .state
            .announcing
            .as_ref()
            .and_then(|a| {
                a.cast_costs
                    .as_ref()
                    .and_then(|costs| costs.origin_forage.as_deref())
                    .or(a.forage.as_deref())
            })
            .or_else(|| {
                self.state
                    .resolving
                    .as_ref()
                    .and_then(|r| r.forage.as_deref())
            });
        if !method && selection.is_none() {
            return None;
        }
        let picking_route = method || choosing && selection.is_some_and(|f| f.route.is_none());
        Some(ForageView {
            player,
            optional: self.state.announcing.is_none(),
            paid: self.state.announcing.as_ref().is_some_and(|a| {
                a.additional_paid
                    && a.cast_costs
                        .as_ref()
                        .is_none_or(|costs| !costs.paying_origin_forage())
            }),
            routes: if picking_route {
                rows.iter()
                    .filter_map(|a| match *a {
                        Action::ChooseForageRoute { route } => Some(route),
                        _ => None,
                    })
                    .collect()
            } else {
                Vec::new()
            },
            route: selection.and_then(|f| f.route),
            selected: selection.map_or_else(Vec::new, |f| f.selected.to_vec()),
            candidates: if choosing && !picking_route {
                Self::listed_objects(rows)
            } else {
                Vec::new()
            },
        })
    }
}

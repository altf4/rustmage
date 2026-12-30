//! Non-target source choice and source-independent next-damage prevention.
//! CR609.7a follows an exact permanent spell through its stack-to-battlefield move.
use super::*;

/// A physical incarnation or a nonmana ability object on the stack.  Keeping
/// these realms distinct never substitutes an ability's source permanent.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(untagged)]
pub enum DamageSourceRef {
    Object(ObjectRef),
    StackObject { stack_object: u64 },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DamageSourceChoiceView {
    pub player: Player,
    pub candidates: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stack_objects: Vec<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<SourceDamageLimitView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_color: Option<crate::cards::ChoiceColor>,
    #[serde(skip_serializing_if = "is_false")]
    pub all_recipients: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub through_end_of_turn: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct SourceDamageLimitView {
    pub recipient: BoundTarget,
    pub remaining: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChosenSourceShieldView {
    pub id: u64,
    pub source: ObjectRef,
    pub controller: Player,
    pub chosen: DamageSourceRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permanent: Option<ObjectRef>,
    pub turn: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub combat_token: Option<Card>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<SourceDamageLimitView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_color: Option<crate::cards::ChoiceColor>,
    #[serde(skip_serializing_if = "is_false")]
    pub all_recipients: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub through_end_of_turn: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shield {
    view: ChosenSourceShieldView,
    item: SpellView,
    ability: Option<u16>,
    permanent_spell: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SourcePreventionState {
    choice: Option<(DamageSourceChoiceView, Option<u16>)>,
    shields: legality_work::Rows<Shield>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SourcePreventionState {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.choice.as_ref().map_or(0, |(choice, _)| {
                choice.candidates.len() * std::mem::size_of::<ObjectRef>()
                    + choice.stack_objects.len() * std::mem::size_of::<u64>()
            })
            + self.shields.len() * std::mem::size_of::<Shield>()
            + self
                .shields
                .iter()
                .map(|shield| shield.item.owned_bytes() - std::mem::size_of::<SpellView>())
                .sum::<usize>()
    }
}

pub(super) fn condition_refers_to_attachment(condition: TriggerCondition) -> bool {
    condition
        .clauses()
        .take_while(|c| {
            !matches!(
                c,
                TriggerCondition::CopiedTemplate(_)
                    | TriggerCondition::ManaSpentAboveSourcePower(_)
                    | TriggerCondition::ManaSpentBelowValue(_)
            )
        })
        .any(|clause| match clause {
            TriggerCondition::When { guard, .. }
            | TriggerCondition::InterveningIf { guard, .. } => {
                guard == StepGuard::AttachedControllerTurn
            }
            _ => false,
        })
}
fn attached_instruction(instruction: &Instruction) -> bool {
    if instruction.copies_subject(Subject::Attached) {
        return true;
    }
    match instruction {
        Instruction::Prepare { subject }
        | Instruction::Unprepare { subject }
        | Instruction::ChooseGrantKeywords { subject, .. }
        | Instruction::Suspect { subject }
        | Instruction::Unsuspect { subject }
        | Instruction::IfSubjectSuspected { subject, .. }
        | Instruction::CreateRole { subject, .. }
        | Instruction::IfSubject { subject, .. }
        | Instruction::IfSubjectSubtype { subject, .. }
        | Instruction::IfSubjectColor { subject, .. }
        | Instruction::GainControl { subject, .. }
        | Instruction::Assimilate(subject)
        | Instruction::Connive { subject, .. }
        | Instruction::ChangeForm { subject, .. }
        | Instruction::AddCharacteristics { subject, .. }
        | Instruction::SwitchPowerToughnessUntilEndOfTurn(subject)
        | Instruction::SetBaseStats { subject, .. }
        | Instruction::SetBaseStatsFromSource { subject }
        | Instruction::SetResolvedBaseStats { subject, .. }
        | Instruction::Grow { subject, .. }
        | Instruction::AddCreatureTypes { subject, .. }
        | Instruction::AddLegendaryCreatureTypes { subject, .. }
        | Instruction::AddBasicLandType { subject, .. }
        | Instruction::SetCreatureTypes { subject, .. }
        | Instruction::GrantKeywords { subject, .. }
        | Instruction::GrantChosenColorHexproof(subject)
        | Instruction::CannotBeBlockedByChosenColor(subject)
        | Instruction::CannotBeBlockedBySubtype { subject, .. }
        | Instruction::DoubleCounterKind { subject, .. }
        | Instruction::DestroyPermanent { subject, .. }
        | Instruction::PutSavedCounters { subject, .. }
        | Instruction::PutCounters { subject, .. }
        | Instruction::PutCountersMixed { subject, .. }
        | Instruction::Tap(subject)
        | Instruction::Untap(subject)
        | Instruction::MarkSaddled(subject)
        | Instruction::Explore(subject)
        | Instruction::GrantAllCreatureTypes(subject)
        | Instruction::RemoveAllCountersFrom(subject) => *subject == Subject::Attached,
        Instruction::ChangeSingleCastSpellTargetToAttached
        | Instruction::CreateNonlegendaryEquippedCopyWithKeywords(_)
        | Instruction::FightAttached
        | Instruction::AttachEquipmentToAttached { .. }
        | Instruction::SacrificeSourceIfAttachedCounters { .. }
        | Instruction::ExileAndCaptureAttachedCopy
        | Instruction::ApplyCapturedAttachedCopy => true,
        _ => false,
    }
}
/// Explicit typed references only; card definitions and hidden zone contents
/// are never scanned for prospective damage capability or private card names.
fn packet_objects(item: &SpellView, objects: &mut Vec<ObjectRef>, stack_objects: &mut Vec<u64>) {
    // chosen_source_objects deduplicates the complete list in one pass.
    let mut add = |r| objects.push(r);
    if let Some(source) = item.source {
        add(source.object);
    }
    for target in &item.targets {
        if let Some(object) = target.object {
            add(object);
        } else if let Target::Stack(stack_object) = target.target {
            stack_objects.push(stack_object);
        }
    }
    for object in [item.entering_object].into_iter().flatten() {
        add(object);
    }
    if let Some(subject) = &item.reflexive_subject {
        add(subject.object);
        for &object in &subject.additional_objects {
            add(object);
        }
    }
    if let Some(movement) = &item.source_move {
        add(movement.before);
        add(movement.after);
    }
    if let Some(crew) = &item.crew {
        for &object in &crew.contributors {
            add(object);
        }
    }
    // A bare "you manifest dread" action does not refer to every card moved
    // while performing it. This diagnostic payload is not a semantic roster.
    if let Some(event) = &item.event_object {
        add(event.object);
        if let EventObjectFacts::CombatDamageCohort {
            battle: Some(battle),
            ..
        } = event.facts
        {
            add(battle);
        }
        for reference in event.semantic_objects.iter().flat_map(|rows| rows.iter()) {
            match *reference {
                DamageSourceRef::Object(object) => add(object),
                DamageSourceRef::StackObject { stack_object } => stack_objects.push(stack_object),
            }
        }
    }
    if let Some(event) = &item.cast_event {
        add(event.object);
    }
    if let Some(event) = &item.creature_combat_event {
        add(event.dealer);
    }
    if let Some(event) = &item.damage_received {
        add(event.recipient);
    }
    if let Some(subjects) = &item.cast_creature_subjects {
        for &object in &subjects.objects {
            add(object);
        }
    }
    if let Some(returning) = &item.return_link {
        add(returning.object);
        if let Some(rows) = &returning.additional_returning {
            for row in rows.iter() {
                add(row.object);
            }
        }
    }
    if let Some(row) = &item.delayed_sacrifice {
        add(row.source);
        for &object in &row.tokens {
            add(object);
        }
    }
    if let Some(row) = &item.delayed_warp_exile {
        add(row.source);
    }
    for rows in [
        &item.exiled_symbol_cards,
        &item.craft_materials,
        &item.exiled_trigger_cards,
    ]
    .into_iter()
    .flatten()
    {
        for &object in rows.iter() {
            add(object);
        }
    }
    if let Some(event) = &item.copy_event {
        // Copying refers to that spell/ability object, not every frozen field
        // used as its template (for example an old Equip bearer).
        match event.spell.semantic_stack_reference() {
            Some(DamageSourceRef::Object(object)) => add(object),
            Some(DamageSourceRef::StackObject { stack_object }) => stack_objects.push(stack_object),
            None => {}
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn packet_attached_sources(&self, item: &SpellView, objects: &mut Vec<ObjectRef>) {
        let program = item.program();
        let uses_attachment = program.is_some_and(|(plan, body)| {
            body.iter().any(attached_instruction)
                || plan.visit_target_predicates(|p| {
                    p == crate::cards::TargetPredicate::OtherThanSourceAttachment
                })
        });
        let condition = match item.kind {
            StackKind::TriggeredAbility { ability } => Some(
                item.trigger_definition().triggers()[usize::from(ability)]
                    .condition
                    .event(),
            ),
            _ => None,
        };
        let attachment_event = matches!(
            condition,
            Some(
                TriggerCondition::EquippedAttacks
                    | TriggerCondition::EquippedAttacksAlone
                    | TriggerCondition::AttachedAttacks
                    | TriggerCondition::AttachedAttacksOrBlocks
                    | TriggerCondition::AttachedBlocks
            )
        );
        if uses_attachment || attachment_event {
            let object = if let Some(event) = &item.attachment_trigger {
                Some(event.recipient)
            } else {
                item.source.and_then(|source| {
                    if self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
                    {
                        self.state.objects[source.id as usize].attached_to
                    } else {
                        item.source_attachment
                    }
                })
            };
            objects.extend(object);
        }
        if program.is_some_and(|(_, body)| {
            body.iter()
                .any(|i| matches!(i, Instruction::PutGrantorCounter(_)))
        }) {
            objects.extend(item.attachment_trigger.as_ref().map(|event| event.grantor));
        }
    }
    fn chosen_source_objects(
        &self,
        required_color: Option<crate::cards::ChoiceColor>,
    ) -> (Vec<ObjectRef>, Vec<u64>) {
        // An ability can refer to the exact source sacrificed to pay for it.
        // Preserve its last known colors rather than inspecting a new object.
        let mut matching_departures = linear::IdSet::default();
        let mut collect_packet =
            |item: &SpellView, objects: &mut Vec<ObjectRef>, stack: &mut Vec<u64>| {
                packet_objects(item, objects, stack);
                if let Some(color) = required_color
                    && let Some(event) = &item.event_object
                    && let EventObjectFacts::DamageActor(source) = &event.facts
                    && event.object == source.reference
                    && source.facts.has_color(color)
                    && self.object_ref(source.object) != source.reference
                {
                    matching_departures.insert(linear::identity(Some(source.reference)));
                }
                if let Some(color) = required_color
                    && let Some(source) = item.source
                    && source.facts.has_color(color)
                    && self.object_ref(source.id) != source.object
                {
                    matching_departures.insert(linear::identity(Some(source.object)));
                }
            };
        let mut stack_objects = Vec::new();
        let mut objects = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                (matches!(object.zone, Zone::Battlefield | Zone::Stack)
                    || (object.zone == Zone::Command && !self.is_face_down(self.object_ref(id))))
                .then_some(self.object_ref(id))
            })
            .collect::<Vec<_>>();
        // Objects referred to by spells/abilities currently on the stack.
        for item in &self.state.stack {
            self.packet_attached_sources(item, &mut objects);
            collect_packet(item, &mut objects, &mut stack_objects);
        }
        // The resolving object remains on the stack until it finishes resolving.
        if let Some(resolving) = &self.state.resolving {
            self.packet_attached_sources(&resolving.item, &mut objects);
            collect_packet(&resolving.item, &mut objects, &mut stack_objects);
        }
        for item in self.delayed_spell_copy_view() {
            self.packet_attached_sources(&item, &mut objects);
            collect_packet(&item, &mut objects, &mut stack_objects);
        }
        if let Some(paradigm) = &self.state.paradigm {
            for item in paradigm.packets() {
                collect_packet(item, &mut objects, &mut stack_objects);
            }
        }
        objects.extend(self.waiting_mana_copy_sources());
        if let Some(rows) = &self.state.death_exile_replacements {
            for row in rows
                .iter()
                .filter(|row| row.expires_turn == self.state.turn)
            {
                objects.push(row.object);
                if row.source_referred {
                    objects.push(row.source);
                }
            }
        }
        // Waiting delayed triggered abilities, including departed exact sources.
        for item in self
            .state
            .delayed_artifact_copies
            .iter()
            .flat_map(|rows| rows.iter())
            .chain(
                self.state
                    .delayed_attack_this_turn
                    .iter()
                    .flat_map(|rows| rows.iter()),
            )
            .chain(
                self.state
                    .delayed_opponent_attack_until_next_turn
                    .iter()
                    .flat_map(|rows| rows.iter()),
            )
            .chain(
                self.state
                    .delayed_main_mana
                    .iter()
                    .flat_map(|rows| rows.iter()),
            )
            .chain(
                self.state
                    .delayed_upkeep_tokens
                    .iter()
                    .flat_map(|rows| rows.iter()),
            )
        {
            self.packet_attached_sources(item, &mut objects);
            collect_packet(item, &mut objects, &mut stack_objects);
        }
        if let Some(rows) = &self.state.delayed_target_events {
            for row in rows
                .iter()
                .filter(|row| row.expires_turn.is_none_or(|turn| turn == self.state.turn))
            {
                objects.push(row.subject);
                collect_packet(&row.packet, &mut objects, &mut stack_objects);
            }
        }
        if let Some(rows) = &self.state.linked_choices {
            for row in &rows.delayed_steps {
                collect_packet(&row.item, &mut objects, &mut stack_objects);
            }
        }
        if let Some(rows) = &self.state.delayed_returns {
            for row in rows.iter() {
                objects.push(row.view.returning.object);
                objects.extend(
                    row.view
                        .returning
                        .additional_returning
                        .iter()
                        .flat_map(|rows| rows.iter())
                        .map(|r| r.object),
                );
                collect_packet(&row.item, &mut objects, &mut stack_objects);
            }
        }
        if let Some(rows) = &self.state.earthbend_returns {
            for row in rows.iter() {
                objects.push(row.subject);
                collect_packet(&row.item, &mut objects, &mut stack_objects);
            }
        }
        if let Some(rows) = &self.state.delayed_sacrifices {
            for row in rows.iter() {
                objects.push(row.view.source);
                objects.extend_from_slice(&row.view.tokens);
            }
        }
        if let Some(warp) = &self.state.warp {
            for row in &warp.delayed {
                objects.push(row.view.source);
            }
        }
        if let Some(rules) = &self.state.combat_rules {
            if let Some(rows) = &rules.begin_combat_this_turn {
                for item in rows.iter() {
                    self.packet_attached_sources(item, &mut objects);
                    collect_packet(item, &mut objects, &mut stack_objects);
                }
            }
            for row in &rules.turn_callbacks {
                collect_packet(&row.item, &mut objects, &mut stack_objects);
            }
        }
        if let Some(roles) = &self.state.roles {
            objects.extend(
                roles
                    .keyword_effects
                    .iter()
                    .filter(|row| {
                        row.rules.contains(Keywords::PREVENT_COMBAT_TO)
                            && row.expires_turn.is_none_or(|turn| turn >= self.state.turn)
                    })
                    .map(|row| row.recipient),
            );
            for row in &roles.source_linked_effects {
                if row.kind == SourceLinkedEffectKind::PreventDamageBy
                    && source_linked_effects::active(self, row)
                {
                    objects.extend([row.source, row.recipient]);
                }
            }
            if let Some(state) = &roles.source_prevention {
                for shield in &state.shields {
                    objects.push(shield.view.source);
                    match shield.view.chosen {
                        DamageSourceRef::Object(object) => objects.push(object),
                        DamageSourceRef::StackObject { stack_object } => {
                            stack_objects.push(stack_object)
                        }
                    }
                    objects.extend(shield.view.permanent);
                }
            }
        }
        linear::order(&mut objects, |&r| linear::identity(Some(r)));
        objects.dedup();
        if let Some(color) = required_color {
            // Ability objects are colorless, independent of their sources.
            stack_objects.clear();
            let query = self.characteristic_query();
            objects.retain(|&object| {
                if self.object_ref(object.card) != object {
                    return matching_departures.contains(linear::identity(Some(object)));
                }
                let card = &self.state.objects[object.card as usize];
                !matches!(card.zone, Zone::Hand | Zone::Library)
                    && (card.zone == Zone::Battlefield || !self.is_face_down(object))
                    && ability_world::CharacteristicWorld::colors(&query, object.card)
                        & (1 << color.index())
                        != 0
            });
        }
        linear::order(&mut stack_objects, |&id| u128::from(id));
        stack_objects.dedup();
        (objects, stack_objects)
    }
    pub(super) fn choose_source_prevention(&mut self, ability: u16) {
        self.start_source_prevention_choice(Some(ability), None, None, false, false);
    }
    pub(super) fn choose_source_prevention_recipients(
        &mut self,
        color: Option<crate::cards::ChoiceColor>,
        all_recipients: bool,
    ) -> bool {
        self.start_source_prevention_choice(None, None, color, all_recipients, false)
    }
    pub(super) fn choose_turn_source_prevention(&mut self) -> bool {
        self.start_source_prevention_choice(None, None, None, false, true)
    }
    pub(super) fn choose_capped_source_prevention(
        &mut self,
        item: &SpellView,
        group: u16,
        remaining: u16,
    ) -> bool {
        if remaining == 0 {
            return false;
        }
        let Some(recipient) = item.targets.iter().copied().find(|&bound| {
            bound.group == group
                && self.same_target_object(bound)
                && match bound.target {
                    Target::Player(_) => true,
                    Target::Card(id) => self.on_battlefield(id),
                    _ => false,
                }
        }) else {
            return false;
        };
        self.start_source_prevention_choice(
            None,
            Some(SourceDamageLimitView {
                recipient,
                remaining,
            }),
            None,
            false,
            false,
        )
    }
    fn start_source_prevention_choice(
        &mut self,
        ability: Option<u16>,
        limit: Option<SourceDamageLimitView>,
        required_color: Option<crate::cards::ChoiceColor>,
        all_recipients: bool,
        through_end_of_turn: bool,
    ) -> bool {
        let player = self
            .state
            .resolving
            .as_ref()
            .or_rollback("resolving prevention")
            .item
            .controller;
        let (candidates, stack_objects) = self.chosen_source_objects(required_color);
        if candidates.is_empty() && stack_objects.is_empty() {
            return false;
        }
        self.state
            .roles
            .get_or_insert_with(Default::default)
            .source_prevention
            .get_or_insert_with(Default::default)
            .choice = Some((
            DamageSourceChoiceView {
                player,
                candidates,
                stack_objects,
                limit,
                required_color,
                all_recipients,
                through_end_of_turn,
            },
            ability,
        ));
        self.state.pending = Pending::DamageSource { player };
        true
    }
    pub(super) fn damage_source_choice(&self, viewer: Player) -> Option<DamageSourceChoiceView> {
        let (choice, _) = self
            .state
            .roles
            .as_ref()?
            .source_prevention
            .as_ref()?
            .choice
            .as_ref()?;
        self.shares_information(viewer, choice.player)
            .then(|| choice.clone())
    }
    pub(super) fn chosen_source_shields(&self) -> Option<Vec<ChosenSourceShieldView>> {
        let rows = &self
            .state
            .roles
            .as_ref()?
            .source_prevention
            .as_ref()?
            .shields;
        (!rows.is_empty()).then(|| rows.iter().map(|row| row.view.clone()).collect())
    }
    pub(super) fn damage_source_choices(&self) -> &[ObjectRef] {
        self.state
            .roles
            .as_ref()
            .and_then(|r| r.source_prevention.as_ref())
            .and_then(|s| s.choice.as_ref())
            .map_or(&[], |(choice, _)| &choice.candidates)
    }
    pub(super) fn damage_stack_source_choices(&self) -> &[u64] {
        self.state
            .roles
            .as_ref()
            .and_then(|r| r.source_prevention.as_ref())
            .and_then(|s| s.choice.as_ref())
            .map_or(&[], |(choice, _)| &choice.stack_objects)
    }
    pub(super) fn finish_source_prevention_choice(&mut self, chosen: DamageSourceRef) {
        let item = self
            .state
            .resolving
            .as_ref()
            .or_rollback("resolving prevention")
            .item
            .clone();
        let permanent_spell = match chosen {
            DamageSourceRef::Object(object) => {
                self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Stack
                    && self.current_kinds(object.card) & (4 | 8) == 0
            }
            DamageSourceRef::StackObject { .. } => false,
        };
        let roles = self.state.roles.as_mut().or_rollback("active roles");
        let id = roles.next_acquisition();
        let state = roles
            .source_prevention
            .as_mut()
            .or_rollback("source prevention");
        let (choice, ability) = state.choice.take().or_rollback("source choice");
        assert!(match chosen {
            DamageSourceRef::Object(object) =>
                legality_work::rows(&choice.candidates).contains(&object),
            DamageSourceRef::StackObject { stack_object } =>
                legality_work::rows(&choice.stack_objects).contains(&stack_object),
        });
        state.shields.push(Shield {
            view: ChosenSourceShieldView {
                id,
                source: item.source.or_rollback("prevention source").object,
                controller: choice.player,
                chosen,
                permanent: None,
                turn: self.state.turn,
                combat_token: None,
                limit: choice.limit,
                required_color: choice.required_color,
                all_recipients: choice.all_recipients,
                through_end_of_turn: choice.through_end_of_turn,
            },
            item,
            ability,
            permanent_spell,
        });
        self.run_program();
    }
    pub(super) fn shield_target_combat_damage_for_tokens(&mut self, item: &SpellView, token: Card) {
        let Some(target) = item.targets.iter().find_map(|bound| {
            bound.object.filter(|object| {
                self.same_target_object(*bound) && self.on_battlefield(object.card)
            })
        }) else {
            return;
        };
        let roles = self.state.roles.get_or_insert_with(Default::default);
        let id = roles.next_acquisition();
        roles
            .source_prevention
            .get_or_insert_with(Default::default)
            .shields
            .push(Shield {
                view: ChosenSourceShieldView {
                    id,
                    source: item.source.or_rollback("prevention source").object,
                    controller: item.controller,
                    chosen: DamageSourceRef::Object(target),
                    permanent: None,
                    turn: self.state.turn,
                    combat_token: Some(token),
                    limit: None,
                    required_color: None,
                    all_recipients: false,
                    through_end_of_turn: false,
                },
                item: item.clone(),
                ability: None,
                permanent_spell: false,
            });
    }
    pub(super) fn capture_source_prevention_departure(&mut self, before: &ObjectView) {
        if let Some(state) = self
            .state
            .roles
            .as_mut()
            .and_then(|r| r.source_prevention.as_mut())
        {
            for shield in &mut state.shields {
                if shield
                    .item
                    .source
                    .is_some_and(|source| source.object == before.reference)
                {
                    shield
                        .item
                        .source
                        .as_mut()
                        .or_rollback("object source")
                        .facts = DamageFacts::from_view(before);
                    shield.item.source_keywords = before.keywords;
                    shield.item.source_tapped = before.tapped;
                    shield.item.source_attachment = before.attached_to;
                    shield.item.source_attached_player = before.attached_to_player;
                    shield
                        .item
                        .refresh_counter_quantities(|kind| before.counters.get(kind));
                }
            }
        }
    }
    pub(super) fn advance_source_prevention_permanents(&mut self, events: &[ZoneChange]) {
        if let Some(state) = self
            .state
            .roles
            .as_mut()
            .and_then(|r| r.source_prevention.as_mut())
        {
            for shield in &mut state.shields {
                if shield.permanent_spell
                    && shield.view.permanent.is_none()
                    && let Some(event) = events.iter().find(|event| {
                        event.moved
                            && DamageSourceRef::Object(event.before.reference) == shield.view.chosen
                            && event.before.zone == Zone::Stack
                            && event.destination == Zone::Battlefield
                    })
                {
                    shield.view.permanent = Some(event.after);
                }
            }
        }
    }
    fn source_shield_matches(&self, shield: &Shield, event: &DamageEvent) -> bool {
        // CR 609.7b checks again at damage time. A temporary mismatch
        // leaves the shield intact for a later qualifying hit.
        if shield
            .view
            .required_color
            .is_some_and(|color| !event.source.facts.has_color(color))
            || shield.view.turn != self.state.turn
            || (shield.view.chosen != DamageSourceRef::Object(event.source.reference)
                && shield.view.permanent != Some(event.source.reference))
        {
            return false;
        }
        if let Some(limit) = shield.view.limit {
            event.target == limit.recipient.target && self.same_target_object(limit.recipient)
        } else if shield.view.combat_token.is_some() {
            event.combat && matches!(event.target, Target::Player(_))
        } else {
            shield.view.all_recipients || event.target == Target::Player(shield.view.controller)
        }
    }
    pub(super) fn source_prevention_candidates(
        &self,
        event: &DamageEvent,
    ) -> Vec<DamagePreventionView> {
        let Some(state) = self
            .state
            .roles
            .as_ref()
            .and_then(|r| r.source_prevention.as_ref())
        else {
            return Vec::new();
        };
        legality_work::relation_reads(state.shields.len());
        state
            .shields
            .iter()
            .filter(|shield| self.source_shield_matches(shield, event))
            .map(|shield| DamagePreventionView {
                source: shield.view.source,
                source_card: shield.item.source.or_rollback("prevention source").card,
                kind: if shield.view.combat_token.is_some() {
                    DamagePreventionKind::CombatSourceForTokens(shield.view.id)
                } else {
                    DamagePreventionKind::ChosenSource(shield.view.id)
                },
            })
            .collect()
    }
    fn remove_source_shield(&mut self, id: u64) -> Shield {
        let state = self
            .state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .source_prevention
            .as_mut()
            .or_rollback("source prevention");
        let index = state
            .shields
            .iter()
            .position(|shield| shield.view.id == id)
            .or_rollback("chosen shield");
        let shield = state.shields.remove(index);
        if state.shields.is_empty() && state.choice.is_none() {
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .source_prevention = None;
        }
        shield
    }
    pub(super) fn consume_combat_prevention(&mut self, id: u64) -> (Player, Card) {
        let shield = self.remove_source_shield(id);
        (
            shield.view.controller,
            shield
                .view
                .combat_token
                .or_rollback("combat prevention shield"),
        )
    }
    pub(super) fn expire_combat_source_prevention(&mut self) {
        if let Some(roles) = &mut self.state.roles
            && let Some(state) = &mut roles.source_prevention
        {
            state
                .shields
                .retain(|shield| shield.view.combat_token.is_none());
            if state.shields.is_empty() && state.choice.is_none() {
                roles.source_prevention = None;
            }
        }
    }
    pub(super) fn whole_damage_event_shield(&self, id: u64) -> bool {
        self.state
            .roles
            .as_ref()
            .and_then(|r| r.source_prevention.as_ref())
            .is_some_and(|s| {
                s.shields
                    .iter()
                    .any(|row| row.view.id == id && row.view.all_recipients)
            })
    }
    pub(super) fn source_prevention_amount(&self, id: u64, event: &DamageEvent) -> Option<i128> {
        self.state
            .roles
            .as_ref()?
            .source_prevention
            .as_ref()?
            .shields
            .iter()
            .find(|shield| shield.view.id == id && self.source_shield_matches(shield, event))
            .map(|shield| {
                shield.view.limit.map_or(event.amount, |limit| {
                    event.amount.min(i128::from(limit.remaining))
                })
            })
    }
    pub(super) fn consume_source_prevention(
        &mut self,
        id: u64,
        event: &DamageEvent,
        prevented: i128,
    ) {
        assert!(prevented > 0 && prevented <= event.amount && event.preventable);
        let state = self
            .state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .source_prevention
            .as_mut()
            .or_rollback("source prevention");
        let active = state
            .shields
            .iter_mut()
            .find(|shield| shield.view.id == id)
            .or_rollback("chosen shield");
        if active.view.through_end_of_turn {
            return;
        }
        if let Some(limit) = &mut active.view.limit {
            limit.remaining -= u16::try_from(prevented).capacity("capped prevention");
            if limit.remaining == 0 {
                self.remove_source_shield(id);
            }
            return;
        }
        let shield = self.remove_source_shield(id);
        let Some(ability) = shield.ability else {
            return;
        };
        let mut item = shield.item;
        item.damage_event = Some(DamageTriggerView {
            dealer: Some(event.source.reference),
            player: shield.view.controller,
            amount: prevented as u128,
            combat: event.combat,
        });
        item.event_player = Some(event.source.controller);
        // The reflexive clause names the exact source, whose controller is
        // read when it resolves. The damage amount remains an event-time fact.
        let pending = self.state.pending_triggers.len();
        self.queue_reflexive(&item, ability, Some(event.source.reference));
        if let Some(packet) = self.state.pending_triggers.get_mut(pending) {
            let object = packet.event_object.get_or_insert_with(|| {
                Box::new(EventObjectView {
                    object: event.source.reference,
                    facts: EventObjectFacts::Controller(event.source.controller),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                })
            });
            if object.object == event.source.reference
                && let EventObjectFacts::DamageActor(saved) = &mut object.facts
            {
                // The hit can come from an ability whose source already left.
                *saved = event.source;
            }
        }
    }
    pub(super) fn expire_source_prevention(&mut self) {
        if let Some(roles) = &mut self.state.roles {
            roles.source_prevention = None;
        }
    }
}

//! Owned non-targeted as-entry copy choices; physical objects remain unchanged until commit.
use super::*;
use crate::cards::EntryCopySource;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EntryCopyExile {
    definition: Card,
    ability: u16,
    object: ObjectRef,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Preparation {
    pub done: bool,
    pub recipe: Option<CopyRecipe>,
    /// A face-down entrant masks layer-one copies until it turns face up.
    pub masked_recipe: Option<Box<CopyRecipe>>,
    /// Face of the actual entrant before applying its entry copy replacement.
    pub entering_face: Option<Card>,
    pub exile: Option<EntryCopyExile>,
    /// Noncopiable counters supplied by the chosen entry copy replacements.
    pub entry_counters: Counters,
    /// The exact donor of the replacement currently printed on the entrant.
    pub(super) origin: Option<ObjectRef>,
    applied: legality_work::Rows<ObjectRef>,
    /// Resolved copy effects already applied to this member of its entry cohort.
    pub(super) external: legality_work::Rows<u64>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Preparation {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.applied.len() * std::mem::size_of::<ObjectRef>()
            + self
                .masked_recipe
                .as_ref()
                .map_or(0, |_| std::mem::size_of::<CopyRecipe>())
            + self.external.len() * std::mem::size_of::<u64>()
            + self.entry_counters.owned_bytes()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryCopyChoiceView {
    pub entrant: ObjectRef,
    /// On this entry, the token was created by embalm rather than another copy effect.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub embalmed: bool,
    /// Original entrant, even after applying a copy replacement.
    pub card: Card,
    /// Definition offering the native copy choice. Absent for external effects alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_definition: Option<Card>,
    /// Exact object that supplied that ability, if it was copied during entry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<ObjectRef>,
    /// Current copiable values, including exceptions already applied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_recipe: Option<Box<CopyRecipe>>,
    /// Graveyard object linked to the current copy's exile trigger, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_exile: Option<ObjectRef>,
    pub optional: bool,
    pub candidates: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub external: Vec<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn needs_copy<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    movement: &entries::EntryMove,
) -> bool {
    let Some(definition) = movement.intrinsic_entry_card() else {
        return false;
    };
    movement.destination == Zone::Battlefield
        && movement.before.zone != Zone::Battlefield
        && !movement.skipped
        && movement.face_down.is_none()
        && definition.entry_copy().is_some()
        && (definition.entry_copy_options().source != EntryCopySource::BattlefieldAfterAttacking
            || world.game().state.players[movement.controller.index()].attacked_this_turn)
        && movement
            .copy_preparation
            .as_ref()
            .is_none_or(|copy| !copy.done)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply_blueprint(movement: &mut entries::EntryMove, mut recipe: CopyRecipe) {
    let original = movement.before.card;
    let options = original.entry_copy_options();
    let added = original.entry_copy_keywords();
    if added != Keywords::NONE || options.name.is_some() {
        let overrides = recipe.overrides.unwrap_or(CopyOverrides::NONE);
        recipe.overrides = Some(CopyOverrides {
            name: options.name.or(overrides.name),
            keywords: overrides.keywords.union(added),
            ..overrides
        });
    }
    if options.exceptions != CopyExceptions::NONE {
        recipe = recipe.with_exceptions(options.exceptions);
    }
    if movement.embalmed && options.source == EntryCopySource::BattlefieldWithEmbalmExceptions {
        let creature_or_kindred = PermanentType::Creature.mask()
            | crate::cards::NoncreatureCardType::Kindred.spell_mask();
        let can_be_zombie = recipe.kinds() & creature_or_kindred != 0;
        if !can_be_zombie {
            // CR 205.3d: copying an animated noncreature cannot add a creature subtype.
            recipe.color_override = Some(1 << crate::cards::ChoiceColor::White.index());
            recipe.exceptions.add_colors = 0;
        }
        recipe = recipe.with_exceptions(CopyExceptions {
            embalm: can_be_zombie,
            without_mana_cost: true,
            ..CopyExceptions::NONE
        });
    }
    replace_blueprint(movement, recipe);
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn replace_blueprint(movement: &mut entries::EntryMove, recipe: CopyRecipe) {
    let original = movement.before.card;
    if movement.source_before.is_none() {
        movement.source_before = Some(Box::new(movement.before.clone()));
    }
    movement.before.card = recipe.definition;
    movement.before.name = recipe
        .overrides
        .and_then(|o| o.name)
        .unwrap_or_else(|| recipe.top().name());
    movement.before.kinds = recipe.kinds();
    movement.before.colors = recipe.copiable_colors();
    movement.before.keywords = recipe
        .intrinsic_keywords()
        .union(recipe.overrides.map_or(Keywords::NONE, |o| o.keywords));
    movement.before.copy_recipe = Some(recipe);
    // CR107.3j: X in the newly acquired entry abilities is independent of
    // the original spell's declared X. Its cast and payment receipts survive.
    movement.x = 0;
    movement.exile_preparation = None;
    movement.devour_preparation = None;
    movement.choice = None;
    movement.life_paid = None;
    movement.attachment = None;
    movement.before.granted_subtypes = Game::entry_replacement_subtypes(movement);
    let base = recipe
        .copiable_base()
        .unwrap_or_else(|| match recipe.top().effect() {
            Effect::Creature(p, t) => Stats {
                power: i128::from(p),
                toughness: i128::from(t),
            },
            _ => Stats::default(),
        });
    movement.before.power = base.power;
    movement.before.toughness = base.toughness;
    // A later entry copy displaces the prior copy's noncopiable instructions,
    // including linked triggers and additional counters (CR 707.9).
    let preparation = movement.copy_preparation.get_or_insert_default();
    if preparation.recipe.is_none() && original.other_face().is_some() {
        preparation.entering_face = Some(original);
    }
    preparation.done = false;
    preparation.recipe = Some(recipe);
    preparation.exile = None;
    preparation.entry_counters = Counters::default();
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn candidate<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    movement: &entries::EntryMove,
    entering: &linear::IdSet,
    id: CardId,
) -> bool {
    let definition = movement.before.card;
    let source = definition.entry_copy_options().source;
    match source {
        EntryCopySource::Battlefield
        | EntryCopySource::BattlefieldAfterAttacking
        | EntryCopySource::BattlefieldWithEmbalmExceptions
        | EntryCopySource::BattlefieldWithCounters
        | EntryCopySource::BattlefieldWithTrigger { .. }
        | EntryCopySource::BattlefieldWithXCounters(_)
        | EntryCopySource::BattlefieldWithCreatureCopyBonus { .. }
        | EntryCopySource::BattlefieldWithTypeCounters(_)
        | EntryCopySource::BattlefieldWithControlledCounter(_)
        | EntryCopySource::BattlefieldAtMostManaSpent => {
            !entering.contains(id)
                && match definition.entry_copy() {
                    Some(value) => value,
                    None => return false,
                }
                .filters
                .iter()
                .any(|&filter| {
                    battlefield_groups::filter_matches_in_world(
                        world,
                        filter,
                        movement.controller,
                        id,
                    )
                })
                && (source != EntryCopySource::BattlefieldAtMostManaSpent
                    || world.mana_value(id)
                        <= movement
                            .cast_payment
                            .map_or(0, |mana| mana.into_iter().map(u64::from).sum()))
        }
        source => {
            // Simultaneous entrants are still in the graveyard during this choice.
            let object = world.object(id);
            object.zone == Zone::Graveyard
                && object.is_card()
                && match source {
                    EntryCopySource::GraveyardCreature { .. }
                    | EntryCopySource::GraveyardCreatureUnlinked => {
                        object.card.front_face().is_creature()
                    }
                    EntryCopySource::GraveyardLand { .. } => object.card.front_face().is_land(),
                    EntryCopySource::Battlefield
                    | EntryCopySource::BattlefieldAfterAttacking
                    | EntryCopySource::BattlefieldWithEmbalmExceptions
                    | EntryCopySource::BattlefieldWithCounters
                    | EntryCopySource::BattlefieldWithTrigger { .. }
                    | EntryCopySource::BattlefieldWithXCounters(_)
                    | EntryCopySource::BattlefieldWithCreatureCopyBonus { .. }
                    | EntryCopySource::BattlefieldWithTypeCounters(_)
                    | EntryCopySource::BattlefieldWithControlledCounter(_)
                    | EntryCopySource::BattlefieldAtMostManaSpent => {
                        unreachable!()
                    }
                }
        }
    }
}

fn prospective_copy_kinds(
    movement: &entries::EntryMove,
    recipe: CopyRecipe,
    preview: impl FnOnce(&entries::EntryMove) -> Option<ObjectView>,
) -> u16 {
    let mut entrant = movement.clone();
    apply_blueprint(&mut entrant, recipe);
    preview(&entrant.replacement_preview()).map_or_else(|| entrant.entry_kinds(), |view| view.kinds)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn chosen_blueprint<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    movement: &entries::EntryMove,
    object: ObjectRef,
    battlefield_recipe: impl FnOnce() -> CopyRecipe,
    preview: impl FnOnce(&entries::EntryMove) -> Option<ObjectView>,
) -> (CopyRecipe, Option<EntryCopyExile>, Option<Counters>) {
    let definition = movement.before.card;
    match definition.entry_copy_options().source {
        EntryCopySource::Battlefield
        | EntryCopySource::BattlefieldAfterAttacking
        | EntryCopySource::BattlefieldWithEmbalmExceptions
        | EntryCopySource::BattlefieldWithTrigger { .. }
        | EntryCopySource::BattlefieldAtMostManaSpent => (battlefield_recipe(), None, None),
        EntryCopySource::BattlefieldWithCreatureCopyBonus {
            keywords,
            plus_one_counters,
        } => {
            let mut recipe = battlefield_recipe();
            let creature = prospective_copy_kinds(movement, recipe, preview) & 1 != 0;
            if creature {
                recipe = recipe.with_exceptions(CopyExceptions {
                    add_keywords: keywords,
                    ..CopyExceptions::NONE
                });
            }
            (
                recipe,
                None,
                creature.then(|| Counters::of(CounterKind::PlusOne, u64::from(plus_one_counters))),
            )
        }
        EntryCopySource::BattlefieldWithTypeCounters(rules) => {
            let recipe = battlefield_recipe();
            let kinds = prospective_copy_kinds(movement, recipe, preview);
            let mut counters = Counters::default();
            for rule in rules {
                if kinds & rule.kinds != 0 {
                    counters.add(rule.kind, rule.amount);
                }
            }
            (recipe, None, Some(counters))
        }
        EntryCopySource::BattlefieldWithXCounters(kind) => (
            battlefield_recipe(),
            None,
            Some(Counters::of(kind, u64::from(movement.x))),
        ),
        EntryCopySource::BattlefieldWithCounters => (
            battlefield_recipe(),
            None,
            Some(world.counter_amounts(object.card).to_owned()),
        ),
        EntryCopySource::BattlefieldWithControlledCounter(kind) => (
            battlefield_recipe(),
            None,
            (world.object(object.card).controller == movement.controller)
                .then(|| Counters::of(kind, 1)),
        ),
        EntryCopySource::GraveyardCreature { exile_trigger } => (
            CopyRecipe::new(world.definition(object.card).front_face()),
            Some(EntryCopyExile {
                definition,
                ability: exile_trigger,
                object,
            }),
            None,
        ),
        EntryCopySource::GraveyardLand { .. } | EntryCopySource::GraveyardCreatureUnlinked => (
            CopyRecipe::new(world.definition(object.card).front_face()),
            None,
            None,
        ),
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply_choice(
    movement: &mut entries::EntryMove,
    object: ObjectRef,
    (recipe, exile, entry_counters): (CopyRecipe, Option<EntryCopyExile>, Option<Counters>),
) {
    let definition = movement.before.card;
    let entrant = movement.before.reference;
    movement.tapped |= matches!(
        definition.entry_copy_options().source,
        EntryCopySource::GraveyardLand { tapped: true }
    );
    apply_blueprint(movement, recipe);
    let preparation = movement
        .copy_preparation
        .as_mut()
        .or_rollback("copy preparation");
    preparation.exile = exile;
    preparation.entry_counters = entry_counters.unwrap_or_default();
    // The same replacement has one opportunity per entry (CR614.5). A
    // replacement copied from another exact object can still apply (CR707.5).
    if recipe.definition.entry_copy().is_some() {
        let used = preparation.origin.replace(object).unwrap_or(entrant);
        let tracks_replacement = |card: Card| {
            matches!(
                card.entry_copy_options().source,
                EntryCopySource::GraveyardLand { .. }
                    | EntryCopySource::BattlefieldWithTrigger { .. }
                    | EntryCopySource::BattlefieldWithXCounters(_)
                    | EntryCopySource::GraveyardCreatureUnlinked
                    | EntryCopySource::BattlefieldWithControlledCounter(_)
                    | EntryCopySource::BattlefieldWithCreatureCopyBonus { .. }
                    | EntryCopySource::BattlefieldWithTypeCounters(_)
            )
        };
        if tracks_replacement(definition) {
            preparation.applied.push(used);
        }
        preparation.done = tracks_replacement(recipe.definition)
            && legality_work::rows(&preparation.applied).contains(&object);
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn entry_copy_offer(&self) -> Option<(usize, &[u64])> {
        match self.state.entry_batch.as_ref()?.offer.as_ref()? {
            entries::EntryOffer::Copy { index, external } => Some((*index, external)),
            _ => None,
        }
    }
    fn next_entry_copy_index(&self) -> Option<usize> {
        let batch = self.state.entry_batch.as_ref()?;
        next_entry_copies::current_index(self, &batch.moves, self.state.active, |m| {
            self.ghost_entry_preview(m)
        })
    }
    // The entrant and replacement effects belong to this pending batch.
    // Native models still depend on the current characteristics of the
    // battlefield, including animations and changes of incarnation.
    pub(super) fn entry_copy_candidates(
        &self,
        index: usize,
        only: Option<ObjectRef>,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let movement = &batch.moves[index];
        let mut entering = linear::IdSet::default();
        let ids = if needs_copy(self, movement) {
            legality_work::relation_reads(batch.moves.len());
            for m in &batch.moves {
                if m.before.zone != Zone::Battlefield {
                    entering.insert(m.before.id);
                }
            }
            self.entry_candidate_ids(only)
        } else {
            0..0
        };
        ids.map(|id| id as CardId)
            .filter(move |&id| candidate(self, movement, &entering, id))
            .map(|id| self.object_ref(id))
    }
    pub(super) fn advance_entry_copies(&mut self) -> bool {
        loop {
            let Some(index) = self.next_entry_copy_index() else {
                if let Some(batch) = &self.state.entry_batch
                    && let Some(roles) = &mut self.state.roles
                {
                    next_entry_copies::retire_used(roles, &batch.moves);
                }
                return false;
            };
            let movement = &self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .moves[index];
            let native = needs_copy(self, movement);
            let external =
                next_entry_copies::applicable(self, movement, |m| self.ghost_entry_preview(m));
            if native && self.entry_copy_candidates(index, None).next().is_none() {
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .moves[index]
                    .copy_preparation
                    .get_or_insert_default()
                    .done = true;
                continue;
            }
            if !native && external.len() == 1 {
                self.apply_next_entry_copy(index, external[0].effect);
                continue;
            }
            let player = movement.controller;
            let offer = entries::EntryOffer::Copy {
                index,
                external: external.into_iter().map(|row| row.effect).collect(),
            };
            self.state
                .entry_batch
                .as_mut()
                .or_rollback("entry batch")
                .offer = Some(offer);
            self.state.pending = Pending::EntryCopy { player };
            return true;
        }
    }
    pub(super) fn choose_entry_copy(&mut self, object: Option<ObjectRef>) {
        let (index, ..) = self.entry_copy_offer().or_rollback("entry copy offer");
        if let Some(object) = object {
            let movement = &self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .moves[index];
            let definition = movement.before.card;
            let mut choice = chosen_blueprint(
                self,
                movement,
                object,
                || self.copiable_recipe(object),
                |m| self.ghost_entry_preview(m),
            );
            // Only a committed copy registers a new donor cohort. A second
            // copy replacement can still displace the entire blueprint.
            if let EntryCopySource::BattlefieldWithTrigger { ability } =
                definition.entry_copy_options().source
            {
                let template = CopiedTriggerTemplate {
                    definition,
                    ability,
                    kind: CopiedTriggerKind::Program,
                    cohort: self.next_role_timestamp(),
                };
                choice.0 = self.recipe_with_triggers(choice.0, [template]);
            }
            apply_choice(
                &mut self
                    .state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .moves[index],
                object,
                choice,
            );
            self.refresh_entry_abilities_after_copy(index);
        } else {
            self.state
                .entry_batch
                .as_mut()
                .or_rollback("entry batch")
                .moves[index]
                .copy_preparation
                .get_or_insert_default()
                .done = true;
        }
    }
    pub(super) fn queue_entry_copy_exile(
        &mut self,
        entrant: ObjectRef,
        controller: Player,
        exile: EntryCopyExile,
    ) {
        let mut source = self.object_view(entrant.card);
        debug_assert_eq!(source.reference, entrant);
        let facts = DamageFacts::from_view(&source);
        // The linked template belongs to the replacement that produced this
        // copy; the actual entrant supplies the reference and characteristics.
        source.card = exile.definition;
        source.controller = controller;
        // The replacement already created this ability, even if another
        // entrant has since caused the copied permanent to lose abilities.
        source.abilities = None;
        source.additional_triggers = 0;
        if self.queue_trigger(&source, usize::from(exile.ability)) {
            let packet = self.state.pending_trigger_mut();
            packet.source.as_mut().or_rollback("object source").facts = facts;
            packet.set_event_object(EventObjectView {
                object: exile.object,
                facts: EventObjectFacts::Identity,
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
    }

    pub(super) fn entry_copy_view(&self, viewer: Player) -> Option<EntryCopyChoiceView> {
        if !matches!(self.state.pending, Pending::EntryCopy { .. }) {
            return None;
        }
        let (index, external) = self.entry_copy_offer()?;
        let movement = &self.state.entry_batch.as_ref()?.moves[index];
        if !entries::visible_mask(
            movement,
            self.information_mask(viewer),
            &self.state.known_hand,
        ) {
            return None;
        }
        let native = needs_copy(self, movement);
        let preparation = movement.copy_preparation.as_deref();
        Some(EntryCopyChoiceView {
            entrant: movement.before.reference,
            embalmed: movement.embalmed,
            card: movement
                .source_before
                .as_ref()
                .map_or(movement.before.card, |v| v.card),
            active_definition: native.then_some(movement.before.card),
            origin: preparation.filter(|_| native).and_then(|p| p.origin),
            copy_recipe: movement
                .before
                .copy_recipe
                .filter(|_| movement.face_down.is_none())
                .map(Box::new),
            linked_exile: preparation.and_then(|p| p.exile).map(|link| link.object),
            optional: native
                && movement
                    .before
                    .card
                    .entry_copy()
                    .is_some_and(|spec| spec.optional),
            external: external.to_vec(),
            candidates: self.choice_hint(|| self.entry_copy_candidates(index, None).collect()),
        })
    }
}

/// Flat layer-one blueprint in an actual or projected object world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn blueprint_in_world<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> CopyRecipe {
    if world.face_down(id) {
        return CopyRecipe::new(world.definition(id));
    }
    let recipe = world.recipe(id);
    if world
        .roles()
        .and_then(|roles| roles.merged_permanent(world.reference(id)))
        .is_some()
    {
        return recipe.with_faces(copies::CopyFaces::Single);
    }
    if let Some(row) = world
        .temporary_copy_rows_state()
        .as_ref()
        .and_then(|rows| rows.iter().find(|row| row.object == world.reference(id)))
    {
        let physical = row
            .original_recipe
            .unwrap_or_else(|| CopyRecipe::new(row.physical_card));
        recipe.with_copy_effect_faces(physical.face_structure())
    } else {
        recipe
    }
}

//! Owned pre-entry attachment/life choices; no object moves until the batch is ready.
use super::ability_world::CharacteristicWorld;
use super::entry_tap::{EntryTapEffect, EntryTapEvent, EntryTapKind};
use super::*;
use crate::cards::{AnimationSpec, ReplacementSpec, StaticAbilityFragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryAttachmentTarget {
    Permanent(ObjectRef),
    Player(Player),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EquipmentAttachment {
    AsEnters(ObjectRef),
    AfterEntry(ObjectRef),
}

impl EquipmentAttachment {
    pub(super) fn recipient(self) -> ObjectRef {
        match self {
            Self::AsEnters(recipient) | Self::AfterEntry(recipient) => recipient,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EntryMove {
    pub token_creation: bool,
    /// The specific creating effect was embalm. This provenance is not copiable.
    pub embalmed: bool,
    pub establishes_day: bool,
    pub entry_emblem: Option<Card>,
    pub exile_preparation: Option<Box<entry_exiles::Preparation>>,
    pub devour_preparation: Option<Box<entry_devour::Preparation>>,
    pub riot: Option<riot::Preparation>,
    pub unleash: Option<bool>,
    pub tribute: Option<tribute::Outcome>,
    pub copy_preparation: Option<Box<entry_copies::Preparation>>,
    pub delayed_return_exile: Option<Box<SpellView>>,
    /// A resolved replacement effect on the exact entrant, independent of its abilities.
    pub exile_on_exit: bool,
    /// Entry-only requirement in addition to the Aura's own enchant restrictions.
    pub attach_to_controlled_creature: bool,
    /// Only a successful entry consumes the controller’s one-shot entry bonus.
    pub uses_next_enchantment_creature_counters: bool,
    pub choice: Option<EntryChoiceValue>,
    pub attachment_copy: Option<Box<CopyRecipe>>,
    pub gift: Option<Box<GiftContext>>,
    pub before: ObjectView,
    /// Previously chosen zone replacement for an atomic cost transaction.
    pub zone_plan: Option<zone_replacements::Plan>,
    /// Original source-zone view when this entry is projected using another face.
    pub source_before: Option<Box<ObjectView>>,
    pub meld: Option<Box<meld::MeldEntry>>,
    /// Exact material exile incarnations attached to this craft return.
    #[allow(
        clippy::box_collection,
        reason = "Rare craft entry context retains one pointer on ordinary entries"
    )]
    pub craft_materials: Option<Box<legality_work::Rows<ObjectRef>>>,
    /// Physical card hidden behind face-down entry characteristics.
    pub face_down: Option<manifest::FaceDownEntry>,
    pub controller: Player,
    /// This immutable as-entry effect can apply only once to the same entry.
    pub opponent_controller_replaced: bool,
    /// Setting a basic land subtype removes the entrant's printed abilities.
    pub loses_printed_entry_abilities: bool,
    /// Protector selected as this Battle enters, before replacement effects.
    pub battle_protector: Option<Player>,
    pub destination: Zone,
    pub tapped: bool,
    pub attachment: Option<ObjectRef>,
    /// An effect specified this exact recipient. An Aura may not choose another.
    pub specified_attachment: Option<EntryAttachmentTarget>,
    pub player_attachment: Option<Player>,
    /// Owned completion tied to this move's actual successful public result.
    pub role_after: Option<(Card, Player)>,
    pub suspect_after: bool,
    /// A surrounding instruction observes only this actual successful entry.
    pub life_bonus: Option<(Player, &'static str, u16)>,
    /// Counters put on this object as part of entering by the surrounding effect.
    pub effect_counter: Option<(CounterKind, u64)>,
    /// A nonzero mask qualifies the surrounding effect's single entry counter.
    pub effect_counter_kinds: u16,
    /// Rare independent type tests and the kinds sampled by the prospective entry query.
    pub type_entry_counters: Option<Box<(&'static [crate::cards::TypeEntryCounter], u16)>>,
    pub effect_counters: &'static [(CounterKind, u64)],
    /// A subsequent placement event after successful entry observers have frozen facts.
    pub post_entry_counters: Option<(Player, &'static [(CounterKind, u64)])>,
    /// Timestamped ability grant after only this move actually enters.
    pub keywords_after: Option<(ObjectRef, Keywords)>,
    pub keywords_after_permanent: bool,
    /// Source-independent abilities granted only after this actual successful return.
    pub attack_trigger_after: Option<Box<mayhem::ReturnedAbilityGrant>>,
    /// Only this surrounding return effect captures its actual public entry result.
    pub equipment_after: bool,
    /// Applied after entry observers freeze their facts, only on successful entry.
    pub blank_with_haste_after: Option<ObjectRef>,
    /// Attach only the successful Equipment entrant to the exact recipient.
    pub attach_equipment_to: Option<EquipmentAttachment>,
    pub return_modification: Option<(ReturnKind, ObjectRef)>,
    pub ghost_vacuum_after: Option<ObjectRef>,
    /// Source-independent type replacement and Food activation as this card enters.
    pub food_return: Option<Card>,
    /// Set artifact card type as it enters, preserving abilities (CR205.1a/611.2e).
    pub artifact_return: bool,
    /// Add a creature form at the same time this exact object enters.
    pub animation: Option<&'static AnimationSpec>,
    /// Source-independent enchantment-only form as it enters.
    pub enchantment_return: bool,
    pub returned_aura: Option<(Card, returned_auras::Spec)>,
    pub attacking: Option<CombatDefender>,
    pub blocking: Option<ObjectRef>,
    pub sneak_paid: bool,
    pub choose_attacking_defender: bool,
    pub attacking_only_opponent_or_planeswalker: bool,
    /// Prospective creature fact frozen before entry replacement choices.
    pub attacking_entry_creature: bool,
    pub skipped: bool,
    pub reveal_hand: bool,
    pub exile_free_until_end: Option<Player>,
    /// An already revealed card stays public during pre-entry choices.
    pub public_origin: bool,
    pub played_land: bool,
    pub life_paid: Option<bool>,
    pub early_entry_choice: Option<entry_tap::EarlyEntryChoice>,
    pub entry_replacement_selected: bool,
    pub offspring_paid: bool,
    pub cast_payment: Option<Mana>,
    pub phyrexian_life: u16,
    pub evoked: bool,
    pub spectacle: bool,
    pub surged: bool,
    pub cast_for_impending: bool,
    pub linked_cast_exile: legality_work::Rows<ObjectRef>,
    pub cast_event: Option<Box<CastPaymentEvent>>,
    /// Subtype history of an actual cast, or a paid reveal copied from one.
    pub cast_with_revealed_or_controlled_subtype: bool,
    pub convokers: Option<SharedVec<ObjectRef>>,
    /// Additive type effect following the exact spell into the prospective entry.
    pub cast_added_creature_types: &'static [&'static str],
    /// Explicit origin of an actual spell cast; absent for reanimation/put effects.
    pub cast_origin: Option<Zone>,
    pub warp_controller: Option<Player>,
    pub blitz_paid: bool,
    pub dash_paid: bool,
    pub delved_keywords: Keywords,
    pub kicker_count: u8,
    pub bargained: bool,
    pub x: u32,
    pub evidence_collected: bool,
    /// Frozen before replacement choices; payments in this event cannot enable it.
    pub counters: Counters,
}
/// Freeze membership before adding counters to any member of the simultaneous entry.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply_player_entry_counter_grants<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    moves: &mut [EntryMove],
    preview: impl Fn(&EntryMove) -> Option<ObjectView>,
) {
    let Some(roles) = world.roles() else { return };
    if roles.next_enchantment_creature_entry_counters == [0; 2]
        && roles.creature_flash_and_entry_counters == [0; 2]
        && roles.creature_entry_counters_this_turn == [0; 2]
    {
        return;
    }
    for movement in moves {
        let index = movement.controller.index();
        let next_enchantment = roles.next_enchantment_creature_entry_counters[index];
        let each_creature = roles.creature_flash_and_entry_counters[index]
            .checked_add(roles.creature_entry_counters_this_turn[index])
            .capacity("creature entry counter grant exhausted");
        if (next_enchantment == 0 && each_creature == 0)
            || movement.skipped
            || movement.destination != Zone::Battlefield
        {
            continue;
        }
        let kinds = movement.prospective_kinds(world, |m| preview(&m.replacement_preview()));
        if kinds & 1 != 0 && each_creature != 0 {
            movement.counters.add(CounterKind::PlusOne, each_creature);
        }
        if kinds & (1 | 32) == (1 | 32) && next_enchantment != 0 {
            movement
                .counters
                .add(CounterKind::PlusOne, next_enchantment);
            movement.uses_next_enchantment_creature_counters = true;
        }
    }
}

/// Use the incoming spell's actual payment, even if the permanent's controller or
/// copiable characteristics changed before entry. Uncast copies have no cast event.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_treasure_mana_entry_counters(
    moves: &mut [EntryMove],
    provider: ObjectRef,
    controller: Player,
    preview: impl Fn(&EntryMove) -> Option<ObjectView>,
) {
    for movement in moves {
        if movement.skipped
            || movement.destination != Zone::Battlefield
            || movement.before.reference == provider
        {
            continue;
        }
        if let Some(event) = &movement.cast_event
            && event.treasure_mana_units > 0
            && preview(&movement.replacement_preview())
                .is_some_and(|view| view.controller == controller && view.is_creature())
        {
            movement
                .counters
                .add(CounterKind::PlusOne, event.treasure_mana_units);
        }
    }
}

/// Apply the same event-local replacement to real and projected entrants. A
/// copy's prospective characteristics are those of the copy, not the original card.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_filtered_creature_entry_counter(
    moves: &mut [EntryMove],
    provider: ObjectRef,
    controller: Player,
    fragment: &StaticAbilityFragment,
    preview: impl Fn(&EntryMove) -> Option<ObjectView>,
) {
    for movement in moves {
        if movement.skipped || movement.destination != Zone::Battlefield {
            continue;
        }
        let Some(view) = preview(&movement.replacement_preview()) else {
            continue;
        };
        if view.controller != controller || !view.is_creature() {
            continue;
        }
        let matches = match fragment {
            StaticAbilityFragment::ControlledAdventureCreatureEntryCounter => {
                view.card.adventure_spell().is_some()
            }
            StaticAbilityFragment::OtherControlledNonHumanEntryCounter => {
                movement.before.reference != provider && !view.has_subtype("Human")
            }
            _ => unreachable!("filtered creature entry rule"),
        };
        if matches {
            movement.counters.add(CounterKind::PlusOne, 1);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_legendary_creature_entry_counter(
    moves: &mut [EntryMove],
    controller: Player,
    kind: CounterKind,
    preview: impl Fn(&EntryMove) -> Option<ObjectView>,
) {
    for movement in moves {
        if !movement.skipped
            && movement.destination == Zone::Battlefield
            && preview(&movement.replacement_preview()).is_some_and(|view| {
                view.controller == controller && view.is_creature() && view.is_legendary()
            })
        {
            movement.counters.add(kind, 1);
        }
    }
}

/// Test the full library for eligibility, then skip cards already entering
/// from it while collecting as much of the replaced payment as possible.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn life_replacement_exile_cards(
    library: impl Iterator<Item = ObjectRef>,
    amount: usize,
    entering: &[EntryMove],
) -> Option<Vec<ObjectRef>> {
    let mut seen = 0;
    let mut cards = Vec::new();
    for reference in library {
        seen += 1;
        if entering.iter().any(|movement| {
            !movement.skipped
                && movement.destination == Zone::Battlefield
                && movement.before.zone == Zone::Library
                && movement.before.reference == reference
        }) {
            continue;
        }
        cards.push(reference);
        if cards.len() == amount {
            return Some(cards);
        }
    }
    (seen >= amount).then_some(cards)
}

/// Owned prepayment state and explicit unpaid-program continuation. The
/// checkpoint is captured before zone replacement planning starts.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AtomicCostCheckpoint {
    pub before: Box<State>,
    pub bytes: usize,
    pub failure_pc: Option<usize>,
    pub components: legality_work::Rows<(ObjectRef, Zone)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryCleanup {
    Token {
        cleanup: temporary_tokens::TokenCleanup,
        death_trigger: Option<u16>,
    },
    NextStep {
        step: TriggerStep,
        relation: CastRelation,
        ability: u16,
    },
    WatchDeath {
        ability: u16,
    },
    TemporaryStatsThenSacrifice(Stats),
    NextEndStepReturnToOwnerHand,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
struct EntryCleanupPacket {
    item: SpellView,
    action: EntryCleanup,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
enum EntryCompletion {
    Cleanup(Box<EntryCleanupPacket>),
    #[allow(
        clippy::box_collection,
        reason = "Only linked returns carry these packets"
    )]
    LinkedExileReturns(Box<legality_work::Rows<DelayedTargetTriggerView>>),
    RememberMovesTo(Zone),
    RememberMovedObjectsTo(Zone),
    RememberPermanents,
    GainReturnedToughness(Player),
    ShuffleLibraries([bool; 2]),
    ExiledTypeReplacements,
    CounterExiledCards(CounterKind),
    RememberRevealedLibrarySingleton(Box<[ObjectRef]>),
    RestoreKnownHandUnlessFaceDownEntry(Box<[ObjectRef]>),
}

/// These choices are determined while resolving the actual entry event.
/// Keep their exact order with the pending batch. Listing, validation and
/// private hints must never rebuild a whole projected world per entrant.
/// No choice survives the next step of entry resolution.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum EntryOffer {
    Copy {
        index: usize,
        external: legality_work::Rows<u64>,
    },
    Entrants(legality_work::Rows<usize>),
    Order {
        index: usize,
        order: EntryReplacementOrderView,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EntryBatch {
    pub frozen: Option<replacements::FrozenTokenSources>,
    pub atomic_cost: Option<Box<AtomicCostCheckpoint>>,
    pub temporary_copy: Option<Box<SpellView>>,
    completion: Option<EntryCompletion>,
    pub captures_result: bool,
    pub copying: bool,
    pub offer: Option<EntryOffer>,
    pub discard_context: Option<discard_events::DiscardContext>,
    pub moves: legality_work::Rows<EntryMove>,
    pub choices: legality_work::Rows<usize>,
    pub next: usize,
    pub counter_next: usize,
    pub entry_bonuses_ready: bool,
    pub counter_order: legality_work::Rows<usize>,
    pub timestamp_order: legality_work::Rows<usize>,
    pub timestamps_ready: bool,
    pub resume: Option<Pending>,
    pub shuffle_after: Option<Player>,
    /// A surrounding effect waits for this immediate entry before its next event.
    pub replacement_resume: Option<Box<replacements::ReplacementState>>,
    /// A devour sacrifice can return linked cards before its entrant arrives.
    pub resume_entry: Option<Box<EntryBatch>>,
    /// Allocated only for events with competing untapped-entry replacements.
    pub tap_events: legality_work::Rows<EntryTapEvent>,
    pub tap_next: usize,
    /// APNAP order shared by Riot and Tribute after the entrant is known.
    pub keyword_choices: Option<Box<riot::ChoiceOrder>>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryMove {
    /// Use the same paid cost for hypothetical entries and the committed move.
    pub(super) fn cast_marker(&self) -> Option<CastMarker> {
        if self.destination != Zone::Battlefield {
            None
        } else if self.cast_for_impending {
            Some(CastMarker::Impending)
        } else if self.blitz_paid {
            Some(CastMarker::Blitz)
        } else if self.dash_paid {
            Some(CastMarker::Dash)
        } else if self.warp_controller.is_some() && self.cast_origin.is_some() {
            Some(CastMarker::Warp)
        } else if self.cast_event.as_ref().is_some_and(|cast| cast.escaped) {
            Some(CastMarker::Escape)
        } else {
            None
        }
    }

    pub(super) fn as_entry_skeleton_source(&self) -> Option<ObjectRef> {
        self.return_modification.and_then(|(kind, source)| {
            (kind == ReturnKind::SkeletonWithoutAbilities).then_some(source)
        })
    }
    fn returns_as_blank_aura(&self) -> bool {
        matches!(
            self.returned_aura,
            Some((_, returned_auras::Spec::ControlledCreature { .. }))
        )
    }
    pub(super) fn intrinsic_entry_card(&self) -> Option<Card> {
        // CR 614.12 sees this ability loss before choosing any of the physical
        // card's as-entry replacements. A land Aura retains those abilities.
        (!self.loses_printed_entry_abilities
            && self.as_entry_skeleton_source().is_none()
            && !self.returns_as_blank_aura())
        .then_some(self.before.card)
    }

    pub(super) fn intrinsic_entry_phyrexian_life(&self) -> u16 {
        self.intrinsic_entry_card()
            .map_or(0, |_| self.phyrexian_life)
    }
    pub(super) fn refresh_printed_entry_abilities<
        W: ability_world::CharacteristicWorld + ?Sized,
    >(
        &mut self,
        world: &W,
        named: &mut Option<std::rc::Rc<subtypes::NamedLandEffects>>,
        preview: impl FnOnce(&Self) -> Option<ObjectView>,
    ) {
        self.loses_printed_entry_abilities = false;
        if self.destination != Zone::Battlefield || self.face_down.is_some() {
            return;
        }
        let Some(roles) = world.roles() else { return };
        if roles.characteristic_sources.is_empty() && roles.ability_removal_sources.is_empty() {
            return;
        }
        let preview_needed = self.requires_characteristic_preview(world);
        let kinds = self.entry_kinds();
        if kinds & (1 | 2) == 0 && !preview_needed {
            return;
        }
        let land_possible = kinds & 2 != 0 || preview_needed;
        let basic_type_setter = land_possible
            && !self.before.card.is_basic_land()
            && subtypes::nonbasic_land_type_setters(world).next().is_some();
        if !basic_type_setter && roles.ability_removal_sources.is_empty() {
            return;
        }
        let named = named.get_or_insert_with(|| ability_evaluation::named_land_effects(world));
        let land_removal = land_possible
            && (basic_type_setter
                || named.has_names(self.controller)
                || named.has_land_nonmana_candidate());
        let enchanted_creature_removal = (kinds & 1 != 0 || preview_needed)
            && named.removes_enchanted_player_creatures(self.controller);
        if !land_removal && !enchanted_creature_removal {
            return;
        }
        let known_creature_removal = enchanted_creature_removal
            && !preview_needed
            && kinds & 1 != 0
            && self.before.card.static_ability_groups().is_empty()
            && named.uncontested_enchanted_player_removal(self.controller);
        let preview = (preview_needed || enchanted_creature_removal && !known_creature_removal)
            .then(|| {
                if enchanted_creature_removal {
                    legality_work::enchanted_player_entry_preview();
                }
                preview(self)
            })
            .flatten();
        let (kinds, name) = preview.as_ref().map_or_else(
            || (kinds, self.before.name),
            |entrant| (entrant.kinds, entrant.name),
        );
        self.loses_printed_entry_abilities = (land_removal
            && kinds & 2 != 0
            && (basic_type_setter
                || named.matches(self.controller, name)
                || named.lands_lose_nonmana_abilities(world)))
            || (enchanted_creature_removal
                && kinds & 1 != 0
                && (known_creature_removal
                    || preview.is_some_and(|entrant| !entrant.printed_abilities_available())));
    }

    pub(super) fn apply_impending_cost(&mut self, cast: Option<CastInfo>) {
        if cast.is_some_and(|cast| cast.impending) {
            let spec = self
                .before
                .card
                .impending_spec()
                .or_rollback("paid impending cost");
            self.cast_for_impending = true;
            self.effect_counter = Some((CounterKind::Time, spec.time_counters));
        }
    }
    pub(super) fn needs_aura_attachment(&self) -> bool {
        if self.returned_aura.is_some() {
            return self.attachment.is_none() && self.specified_attachment.is_none();
        }
        !self.artifact_return
            && !self.enchantment_return
            && self.specified_attachment.is_none()
            && (self.before.card.aura().is_some() && self.attachment.is_none()
                || self.before.card.enchants_player() && self.player_attachment.is_none())
    }
    pub(super) fn equipment_attachment(&self) -> Option<EquipmentAttachment> {
        match (
            self.attach_equipment_to,
            self.specified_attachment,
            self.attachment,
        ) {
            // The entering face may be Equipment. The shared attachment rules check
            // its actual characteristics, protection and the bearer before entry triggers.
            (None, Some(EntryAttachmentTarget::Permanent(target)), None) => {
                Some(EquipmentAttachment::AsEnters(target))
            }
            (equipment, _, _) => equipment,
        }
    }
    pub(super) fn apply_entry_prohibitions<W: ability_world::CharacteristicWorld + ?Sized>(
        &mut self,
        world: &W,
    ) {
        if self.destination == Zone::Battlefield
            && world.battlefield_entry_prohibited(
                self.before.id,
                self.entry_kinds(),
                self.face_down.is_some(),
            )
        {
            self.skipped = true;
        }
    }
    pub(super) fn is_uncast_entry<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        include_tokens: bool,
    ) -> bool {
        let entrant = world.object(self.before.id);
        self.destination == Zone::Battlefield
            && !self.skipped
            && world.reference(self.before.id) == self.before.reference
            && (entrant.is_card()
                || include_tokens && (entrant.is_token() || entrant.is_spell_copy()))
            && self
                .cast_event
                .as_ref()
                .is_none_or(|event| event.object != self.before.reference)
    }

    pub(super) fn reject_aura_entry(&mut self) {
        self.attachment = None;
        self.player_attachment = None;
        if self.before.zone == Zone::Stack {
            self.destination = Zone::Graveyard;
        } else {
            self.skipped = true;
        }
    }
    pub(super) fn prevent_battle_entry_attachment(&mut self) {
        let kinds = self.entry_kinds();
        if self.destination != Zone::Battlefield || kinds & crate::cards::BATTLE_KIND == 0 {
            return;
        }
        // CR310.10 and CR303.4g/i apply even to an already selected attachment.
        if kinds & 32 != 0
            && (self.before.card.aura().is_some() || self.before.card.enchants_player())
        {
            self.reject_aura_entry();
        } else {
            self.attachment = None;
            self.player_attachment = None;
        }
    }
    pub(super) fn entry_snow(&self, preview: Option<&ObjectView>) -> bool {
        preview.map_or_else(
            || self.face_down.is_none() && self.before.card.is_snow(),
            |view| view.snow,
        )
    }
    pub(super) fn intrinsic_entry_tapped(&self) -> EntryTapped {
        self.intrinsic_entry_card()
            .map_or(EntryTapped::Never, Card::entry_tapped)
    }
    pub(super) fn intrinsic_entry_choice(&self) -> Option<EntryChoiceKind> {
        let choice = self.intrinsic_entry_card()?.entry_choice()?;
        (!matches!(
            self.early_entry_choice,
            Some(entry_tap::EarlyEntryChoice::ReturnFinished(_))
        ))
        .then_some(choice)
    }
    fn prospective_kinds<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        preview: impl FnOnce(&Self) -> Option<ObjectView>,
    ) -> u16 {
        if self.requires_characteristic_preview(world) {
            preview(self).map_or_else(|| self.entry_kinds(), |view| view.kinds)
        } else {
            self.entry_kinds()
        }
    }
    pub(super) fn qualify_effect_counter<W: ability_world::CharacteristicWorld + ?Sized>(
        &mut self,
        world: &W,
        preview: impl FnOnce(&Self) -> Option<ObjectView>,
    ) {
        if (self.effect_counter_kinds == 0 || self.effect_counter.is_none())
            && self.type_entry_counters.is_none()
        {
            return;
        }
        let kinds = self.prospective_kinds(world, preview);
        if self.effect_counter_kinds != 0 && kinds & self.effect_counter_kinds == 0 {
            self.effect_counter = None;
        }
        if let Some(rules) = self.type_entry_counters.as_mut() {
            rules.1 = kinds;
        }
    }

    pub(super) fn surrounding_entry_counters(
        &self,
    ) -> impl Iterator<Item = (CounterKind, u64)> + use<> {
        let (rules, kinds) = self
            .type_entry_counters
            .as_deref()
            .copied()
            .unwrap_or((&[], 0));
        self.effect_counters
            .iter()
            .copied()
            .chain(self.effect_counter)
            .chain(rules.iter().filter_map(move |rule| {
                (rule.kinds & kinds != 0).then_some((rule.kind, rule.amount))
            }))
    }

    pub(super) fn abilityless_entry_counters(&self) -> Counters {
        let mut counters = Counters::default();
        if self.destination == Zone::Battlefield {
            for (kind, amount) in self.surrounding_entry_counters() {
                counters.add(kind, amount);
            }
        }
        counters
    }

    /// Copy recipes and applicable continuous effects can change the prospective entrant.
    pub(super) fn requires_characteristic_preview<
        W: ability_world::CharacteristicWorld + ?Sized,
    >(
        &self,
        world: &W,
    ) -> bool {
        self.cast_for_impending
            || self.ghost_vacuum_after.is_some()
            || self.animation.is_some()
            || self.entry_characteristic_addition().is_some()
            || self.as_entry_skeleton_source().is_some()
            || self.returns_as_blank_aura()
            || self.as_entry_treasure_source().is_some()
            || self.before.copy_recipe.is_some()
            || characteristic_layers::fast_entry_kinds(
                world,
                self.before.id,
                self.controller,
                self.entry_kinds(),
                self.counters.loyalty,
                !self.before.is_token(),
                self.returns_as_blank_aura() || self.before.has_subtype("Aura"),
            ) != self.entry_kinds()
            || (self.entry_kinds() & 1 != 0
                && characteristic_layers::other_creatures_food_timestamp(world, self.before.id)
                    .is_some())
            || self
                .copy_preparation
                .as_ref()
                .is_some_and(|copy| copy.recipe.is_some())
            || self
                .before
                .card
                .static_ability_groups()
                .iter()
                .any(|group| group.first_layer == crate::cards::AbilityLayer::Type)
    }
    pub(super) fn project_printed_face(&mut self, face: Card) {
        self.source_before = Some(Box::new(self.before.clone()));
        self.before.card = face;
        self.before.kinds = face.kind_mask();
        self.before.colors = face.colors();
        self.before.name = face.name();
        self.before.keywords = face.keywords();
        (self.before.power, self.before.toughness) = match face.effect() {
            Effect::Creature(power, toughness) => (i128::from(power), i128::from(toughness)),
            _ => (0, 0),
        };
    }

    pub(super) fn replacement_preview(&self) -> Self {
        let mut movement = self.clone();
        if self.as_entry_skeleton_source().is_none()
            && self.as_entry_treasure_source().is_none()
            && self.entry_characteristic_addition().is_none()
        {
            movement.return_modification = None;
        }
        movement
    }

    pub(super) fn entry_characteristic_addition(
        &self,
    ) -> Option<crate::cards::CharacteristicAddition> {
        match self.return_modification {
            Some((ReturnKind::Characteristics(addition), _)) => Some(addition),
            _ => None,
        }
    }

    pub(super) fn choose_projected_battle_protector(&mut self, kinds: u16, siege: bool) {
        self.battle_protector =
            if self.destination == Zone::Battlefield && kinds & crate::cards::BATTLE_KIND != 0 {
                Some(if siege {
                    self.controller.other()
                } else {
                    self.controller
                })
            } else {
                None
            };
    }
    pub(super) fn choose_battle_protector(&mut self) {
        self.choose_projected_battle_protector(
            self.entry_kinds(),
            Game::entry_choice_subtypes(self).has(self.before.card, "Siege"),
        );
    }
    pub(super) fn as_entry_treasure_source(&self) -> Option<ObjectRef> {
        self.return_modification
            .and_then(|(kind, source)| (kind == ReturnKind::Treasure).then_some(source))
    }
    pub(super) fn entry_kinds(&self) -> u16 {
        if self.food_return.is_some() || self.as_entry_treasure_source().is_some() {
            16
        } else if self.artifact_return || self.enchantment_return {
            (if self.enchantment_return { 32 } else { 16 }) | (self.before.kinds & (4 | 8))
        } else if let Some(animation) = self.animation {
            self.before.kinds | 1 | (16 * u16::from(animation.artifact))
        } else {
            self.before.kinds
                | self
                    .entry_characteristic_addition()
                    .map_or(0, |addition| addition.card_types)
        }
    }
    pub(super) fn from_view(before: ObjectView, destination: Zone, tapped: bool) -> Self {
        EntryMove {
            token_creation: false,
            embalmed: false,
            establishes_day: false,
            entry_emblem: None,
            exile_preparation: None,
            devour_preparation: None,
            riot: None,
            unleash: None,
            tribute: None,
            copy_preparation: None,
            delayed_return_exile: None,
            exile_on_exit: false,
            attach_to_controlled_creature: false,
            uses_next_enchantment_creature_counters: false,
            choice: None,
            attachment_copy: None,
            gift: None,
            face_down: None,
            controller: before.controller,
            opponent_controller_replaced: false,
            loses_printed_entry_abilities: false,
            battle_protector: None,
            before,
            source_before: None,
            meld: None,
            craft_materials: None,
            zone_plan: None,
            destination,
            tapped,
            attachment: None,
            specified_attachment: None,
            player_attachment: None,
            role_after: None,
            suspect_after: false,
            life_bonus: None,
            effect_counter: None,
            effect_counter_kinds: 0,
            type_entry_counters: None,
            effect_counters: &[],
            post_entry_counters: None,
            keywords_after: None,
            keywords_after_permanent: false,
            attack_trigger_after: None,
            equipment_after: false,
            blank_with_haste_after: None,
            attach_equipment_to: None,
            return_modification: None,
            ghost_vacuum_after: None,
            food_return: None,
            artifact_return: false,
            animation: None,
            enchantment_return: false,
            returned_aura: None,
            attacking: None,
            blocking: None,
            sneak_paid: false,
            choose_attacking_defender: false,
            attacking_only_opponent_or_planeswalker: false,
            attacking_entry_creature: false,
            skipped: false,
            reveal_hand: false,
            exile_free_until_end: None,
            public_origin: false,
            played_land: false,
            life_paid: None,
            early_entry_choice: None,
            entry_replacement_selected: false,
            offspring_paid: false,
            cast_payment: None,
            phyrexian_life: 0,
            evoked: false,
            spectacle: false,
            surged: false,
            cast_for_impending: false,
            linked_cast_exile: Default::default(),
            cast_event: None,
            cast_with_revealed_or_controlled_subtype: false,
            convokers: None,
            cast_added_creature_types: &[],
            cast_origin: None,
            warp_controller: None,
            blitz_paid: false,
            dash_paid: false,
            delved_keywords: Keywords::NONE,
            kicker_count: 0,
            bargained: false,
            x: 0,
            evidence_collected: false,
            counters: Counters::default(),
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryBatch {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.frozen.as_ref().map_or(0, |sources| sources.bytes())
            + match &self.offer {
                Some(EntryOffer::Copy { external, .. }) => {
                    external.len() * std::mem::size_of::<u64>()
                }
                Some(EntryOffer::Entrants(indices)) => indices.len() * std::mem::size_of::<usize>(),
                _ => 0,
            }
            + self.atomic_cost.as_ref().map_or(0, |a| {
                std::mem::size_of::<AtomicCostCheckpoint>()
                    + a.bytes
                    + a.components.len() * std::mem::size_of::<(ObjectRef, Zone)>()
            })
            + self.temporary_copy.as_ref().map_or(0, |item| {
                std::mem::size_of::<SpellView>() + item.owned_bytes()
            })
            + match &self.completion {
                Some(EntryCompletion::Cleanup(packet)) => {
                    std::mem::size_of::<EntryCleanupPacket>() + packet.item.owned_bytes()
                }
                Some(EntryCompletion::LinkedExileReturns(rows)) => {
                    delayed_target_events::owned_bytes(rows)
                }
                Some(
                    EntryCompletion::RememberRevealedLibrarySingleton(revealed)
                    | EntryCompletion::RestoreKnownHandUnlessFaceDownEntry(revealed),
                ) => std::mem::size_of_val(revealed.as_ref()),
                _ => 0,
            }
            + self.discard_context.as_ref().map_or(0, |c| c.owned_bytes())
            + self.moves.len() * std::mem::size_of::<EntryMove>()
            + self
                .moves
                .iter()
                .filter(|m| m.attack_trigger_after.is_some())
                .count()
                * std::mem::size_of::<mayhem::ReturnedAbilityGrant>()
            + self
                .moves
                .iter()
                .map(|m| {
                    m.meld
                        .as_ref()
                        .map_or(0, |_| std::mem::size_of::<meld::MeldEntry>())
                        + m.delayed_return_exile.as_ref().map_or(0, |item| {
                            std::mem::size_of::<SpellView>() + item.owned_bytes()
                        })
                        + m.exile_preparation.as_ref().map_or(0, |p| p.bytes())
                        + m.devour_preparation.as_ref().map_or(0, |p| p.bytes())
                        + m.copy_preparation.as_ref().map_or(0, |copy| copy.bytes())
                        + m.attachment_copy
                            .as_deref()
                            .map_or(0, std::mem::size_of_val)
                        + m.type_entry_counters
                            .as_deref()
                            .map_or(0, std::mem::size_of_val)
                        + m.counters.owned_bytes()
                        + std::mem::size_of_val(m.linked_cast_exile.as_slice())
                        + m.before.owned_bytes()
                        + m.source_before
                            .as_ref()
                            .map_or(0, |v| std::mem::size_of::<ObjectView>() + v.owned_bytes())
                        + m.craft_materials.as_ref().map_or(0, |v| {
                            std::mem::size_of::<Vec<ObjectRef>>()
                                + v.len() * std::mem::size_of::<ObjectRef>()
                        })
                })
                .sum::<usize>()
            + self
                .tap_events
                .iter()
                .map(EntryTapEvent::bytes)
                .sum::<usize>()
            + self.moves.iter().filter(|m| m.cast_event.is_some()).count()
                * std::mem::size_of::<CastPaymentEvent>()
            + self.moves.iter().filter(|m| m.gift.is_some()).count()
                * std::mem::size_of::<GiftContext>()
            + self.keyword_choices.as_ref().map_or(0, |riot| {
                std::mem::size_of::<riot::ChoiceOrder>()
                    + riot.order.len() * std::mem::size_of::<usize>()
            })
            + self.choices.len() * std::mem::size_of::<usize>()
            + self.counter_order.len() * std::mem::size_of::<usize>()
            + self.timestamp_order.len() * std::mem::size_of::<usize>()
            + self.resume.as_ref().map_or(0, Pending::owned_bytes)
            + self.replacement_resume.as_ref().map_or(0, |f| f.bytes())
            + self.resume_entry.as_ref().map_or(0, |batch| batch.bytes())
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct AuraAttachmentView {
    pub aura: ObjectRef,
    pub card: Card,
    pub attachment: ObjectRef,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct AuraPlayerAttachmentView {
    pub aura: ObjectRef,
    pub card: Card,
    pub player: Player,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct AuraEntryView {
    pub aura: ObjectRef,
    pub card: Card,
    pub candidates: Vec<ObjectRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub player_candidates: Vec<Player>,
    pub selected: Vec<AuraAttachmentView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub selected_player_attachments: Vec<AuraPlayerAttachmentView>,
    pub selected_life: Vec<EntryLifeSelection>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EntryLifeSelection {
    pub object: ObjectRef,
    pub card: Card,
    pub cost: u32,
    pub paid: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EntryLifeView {
    pub object: ObjectRef,
    pub card: Card,
    pub cost: u32,
    /// Another effect already requires tapped entry. Paying does not undo it.
    pub already_tapped: bool,
    pub selected: Vec<EntryLifeSelection>,
    pub selected_attachments: Vec<AuraAttachmentView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub selected_player_attachments: Vec<AuraPlayerAttachmentView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn visible(m: &EntryMove, viewer: Player, known_hand: &[ObjectRef]) -> bool {
    visible_mask(m, 1 << viewer.index(), known_hand)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn visible_mask(m: &EntryMove, viewers: u8, known_hand: &[ObjectRef]) -> bool {
    visible_origin(m, viewers) || known_hand.contains(&m.before.reference)
}
fn visible_origin(m: &EntryMove, viewers: u8) -> bool {
    m.public_origin
        || viewers & (1 << m.before.owner.index()) != 0
        || !matches!(m.before.zone, Zone::Hand | Zone::Library)
}
/// An item known before the batch must still be the same incarnation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn batch_visibility(
    viewers: u8,
    known_hand: &[ObjectRef],
) -> impl Fn(&EntryMove) -> bool + use<> {
    let known = linear::IdSet::objects(known_hand);
    move |m| {
        visible_origin(m, viewers) || known.contains(linear::identity(Some(m.before.reference)))
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryBatch {
    fn selected_life(&self, visible: &dyn Fn(&EntryMove) -> bool) -> Vec<EntryLifeSelection> {
        self.moves
            .iter()
            .filter(|m| visible(m))
            .filter_map(|m| {
                let EntryTapped::PayLife(cost) = m.before.card.entry_tapped() else {
                    return None;
                };
                Some(EntryLifeSelection {
                    object: m.before.reference,
                    card: m.before.card,
                    cost,
                    paid: m.life_paid?,
                })
            })
            .collect()
    }
    fn selected_player_attachments(
        &self,
        visible: &dyn Fn(&EntryMove) -> bool,
    ) -> Vec<AuraPlayerAttachmentView> {
        self.moves
            .iter()
            .filter(|m| visible(m))
            .filter_map(|movement| {
                Some(AuraPlayerAttachmentView {
                    aura: movement.before.reference,
                    card: movement.before.card,
                    player: movement.player_attachment?,
                })
            })
            .collect()
    }
    fn selected_attachments(
        &self,
        visible: &dyn Fn(&EntryMove) -> bool,
    ) -> Vec<AuraAttachmentView> {
        self.moves
            .iter()
            .filter(|m| visible(m))
            .filter_map(|m| {
                Some(AuraAttachmentView {
                    aura: m.before.reference,
                    card: m.before.card,
                    attachment: m.attachment?,
                })
            })
            .collect()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn aura_can_enchant(
        &self,
        aura: Card,
        controller: Player,
        target: ObjectRef,
    ) -> bool {
        ability_world::aura_can_enchant(
            self,
            aura,
            controller,
            aura.colors(),
            GrantedSubtypes::default,
            target,
        )
    }
    pub(super) fn battlefield_aura_can_enchant(&self, aura: CardId, target: ObjectRef) -> bool {
        let object = &self.state.objects[aura as usize];
        if let Some(row) = returned_auras::row(self, aura) {
            return returned_auras::can_enchant(
                self,
                object.card,
                object.text_changes,
                object.controller,
                ability_world::CharacteristicWorld::colors(self, aura),
                self.current_kinds(aura),
                || self.object_mana_value(aura),
                self.granted_subtypes(aura),
                row.spec,
                target,
            );
        }
        ability_world::aura_can_enchant_with_kinds(
            &self.characteristic_query(),
            object.card,
            object.text_changes,
            object.controller,
            ability_world::CharacteristicWorld::colors(self, aura),
            self.current_kinds(aura),
            || self.object_mana_value(aura),
            || self.granted_subtypes(aura),
            target,
        )
    }
    fn can_replace_entry_controller(movement: &EntryMove) -> bool {
        movement.destination == Zone::Battlefield
            && movement.before.zone != Zone::Battlefield
            && !movement.skipped
            && movement.face_down.is_none()
            && !movement.opponent_controller_replaced
            && movement
                .intrinsic_entry_card()
                .is_some_and(Card::enters_under_opponent_control)
    }

    pub(super) fn replace_entry_controller(&self, movement: &mut EntryMove) {
        if Self::can_replace_entry_controller(movement)
            && self
                .ghost_entry_preview(&movement.replacement_preview())
                .is_none_or(|view| view.printed_abilities_available())
        {
            movement.controller = movement.controller.other();
            movement.opponent_controller_replaced = true;
        }
    }

    /// A new copy blueprint can acquire an earlier-priority replacement or
    /// change how the existing continuous effects apply to this entrant.
    pub(super) fn refresh_entry_abilities_after_copy(&mut self, index: usize) {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let mut movement = batch.moves[index].clone();
        let mut named = None;
        movement.refresh_printed_entry_abilities(self, &mut named, |entry| {
            self.ghost_entry_preview(&entry.replacement_preview())
        });
        let original_controller = movement.controller;
        self.replace_entry_controller(&mut movement);
        if movement.controller != original_controller {
            movement.refresh_printed_entry_abilities(self, &mut named, |entry| {
                self.ghost_entry_preview(&entry.replacement_preview())
            });
        }
        self.state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index] = movement;
    }

    pub(super) fn raw_entry_controller(
        &self,
        before: &ObjectView,
        destination: Zone,
        controller: Option<Player>,
    ) -> Option<Player> {
        if destination != Zone::Battlefield || !before.card.enters_under_opponent_control() {
            return controller;
        }
        let mut movement = EntryMove::from_view(before.clone(), destination, false);
        movement.controller = controller.unwrap_or(before.controller);
        self.replace_entry_controller(&mut movement);
        Some(movement.controller)
    }

    pub(super) fn entry_move(&self, id: CardId, destination: Zone, tapped: bool) -> EntryMove {
        let mut movement = EntryMove::from_view(self.object_view(id), destination, tapped);
        if movement.before.zone == Zone::Stack && destination == Zone::Battlefield {
            movement.cast_added_creature_types =
                self.cast_added_creature_types(movement.before.reference);
        }
        movement
    }
    pub(super) fn stage_entries(&mut self, moves: Vec<EntryMove>, shuffle_after: Option<Player>) {
        self.stage_entries_inner(moves, shuffle_after, None, None, None, None);
    }

    pub(super) fn stage_entries_then_shuffle_libraries(
        &mut self,
        moves: Vec<EntryMove>,
        players: [bool; 2],
    ) {
        if moves.is_empty() {
            self.shuffle_participating_libraries(players);
        } else {
            self.stage_entries_inner(
                moves,
                None,
                None,
                None,
                None,
                Some(EntryCompletion::ShuffleLibraries(players)),
            );
        }
    }

    fn shuffle_participating_libraries(&mut self, players: [bool; 2]) {
        for player in [self.state.active, self.state.active.other()] {
            if players[player.index()] {
                self.shuffle_library_cards(player);
            }
        }
    }
    pub(super) fn stage_private_hand_entries(&mut self, player: Player, moves: Vec<EntryMove>) {
        let completion = if moves.is_empty() {
            None
        } else {
            let known = self.state.known_hand.clone();
            self.obscure_private_hand_selection(player);
            (known != self.state.known_hand).then(|| {
                EntryCompletion::RestoreKnownHandUnlessFaceDownEntry(known.into_iter().collect())
            })
        };
        self.stage_entries_inner(moves, None, None, None, None, completion);
    }

    pub(super) fn stage_revealed_library_entry(
        &mut self,
        movement: EntryMove,
        player: Player,
        revealed: Box<[ObjectRef]>,
    ) {
        self.stage_entries_inner(
            vec![movement],
            Some(player),
            None,
            None,
            None,
            Some(EntryCompletion::RememberRevealedLibrarySingleton(revealed)),
        );
    }

    pub(super) fn return_target_and_gain_toughness(&mut self, item: &SpellView) {
        let Some(target) = item.targets.first().and_then(|bound| bound.object) else {
            return;
        };
        if self.object_ref(target.card) != target
            || self.state.objects[target.card as usize].zone != Zone::Graveyard
        {
            return;
        }
        let movement = self.entry_move(target.card, Zone::Battlefield, false);
        self.stage_entries_inner(
            vec![movement],
            None,
            None,
            None,
            None,
            Some(EntryCompletion::GainReturnedToughness(item.controller)),
        );
    }
    pub(super) fn stage_linked_exile_returns(
        &mut self,
        moves: Vec<EntryMove>,
        triggers: Vec<DelayedTargetTriggerView>,
    ) {
        let completion = (!triggers.is_empty())
            .then(|| EntryCompletion::LinkedExileReturns(Box::new(triggers.into())));
        self.stage_entries_inner(moves, None, None, None, None, completion);
    }
    pub(super) fn exile_target_cards_with_counter(&mut self, item: &SpellView, kind: CounterKind) {
        let moves = item
            .targets
            .iter()
            .filter(|bound| self.same_target_object(**bound))
            .filter_map(|bound| bound.object)
            .map(|target| self.entry_move(target.card, Zone::Exile, false))
            .collect::<Vec<_>>();
        if !moves.is_empty() {
            self.stage_entries_inner(
                moves,
                None,
                None,
                None,
                None,
                Some(EntryCompletion::CounterExiledCards(kind)),
            );
        }
    }

    pub(super) fn stage_exile_for_type_replacements(&mut self, moves: Vec<EntryMove>) {
        self.stage_entries_inner(
            moves,
            None,
            None,
            None,
            None,
            Some(EntryCompletion::ExiledTypeReplacements),
        );
    }
    pub(super) fn stage_entries_remembering_moves(
        &mut self,
        moves: Vec<EntryMove>,
        destination: Zone,
    ) {
        self.stage_entries_inner(
            moves,
            None,
            None,
            None,
            None,
            Some(EntryCompletion::RememberMovesTo(destination)),
        );
    }
    pub(super) fn stage_entries_remembering_permanents(
        &mut self,
        moves: Vec<EntryMove>,
        shuffle_after: Option<Player>,
    ) {
        self.stage_entries_inner(
            moves,
            shuffle_after,
            None,
            None,
            None,
            Some(EntryCompletion::RememberPermanents),
        );
    }
    pub(super) fn stage_entries_remembering_objects(
        &mut self,
        moves: Vec<EntryMove>,
        destination: Zone,
        shuffle_after: Option<Player>,
    ) {
        self.stage_entries_inner(
            moves,
            shuffle_after,
            None,
            None,
            None,
            Some(EntryCompletion::RememberMovedObjectsTo(destination)),
        );
    }
    pub(super) fn stage_discard_entries(
        &mut self,
        moves: Vec<EntryMove>,
        context: discard_events::DiscardContext,
    ) {
        self.stage_entries_inner(moves, None, Some(context), None, None, None);
    }
    pub(super) fn stage_temporary_copy_entries(&mut self, moves: Vec<EntryMove>, item: &SpellView) {
        self.stage_entries_inner(moves, None, None, Some(Box::new(item.clone())), None, None);
    }
    pub(super) fn stage_atomic_cost_entries(
        &mut self,
        moves: Vec<EntryMove>,
        checkpoint: AtomicCostCheckpoint,
    ) {
        self.stage_entries_inner(moves, None, None, None, Some(Box::new(checkpoint)), None);
    }
    pub(super) fn stage_entries_with_delayed_sacrifice(
        &mut self,
        moves: Vec<EntryMove>,
        item: &SpellView,
    ) {
        self.stage_entries_with_cleanup(
            moves,
            item,
            EntryCleanup::Token {
                cleanup: temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                death_trigger: None,
            },
        );
    }
    pub(super) fn stage_entries_with_cleanup(
        &mut self,
        moves: Vec<EntryMove>,
        item: &SpellView,
        action: EntryCleanup,
    ) {
        self.stage_entries_inner(
            moves,
            None,
            None,
            None,
            None,
            Some(EntryCompletion::Cleanup(Box::new(EntryCleanupPacket {
                item: item.clone(),
                action,
            }))),
        );
    }
    pub(super) fn stage_simultaneous_entries(
        &mut self,
        moves: Vec<EntryMove>,
        frozen: Option<replacements::FrozenTokenSources>,
    ) {
        self.stage_entry_transaction(moves, None, None, None, None, None, frozen);
    }

    fn stage_entries_inner(
        &mut self,
        moves: Vec<EntryMove>,
        shuffle_after: Option<Player>,
        discard_context: Option<discard_events::DiscardContext>,
        temporary_copy: Option<Box<SpellView>>,
        atomic_cost: Option<Box<AtomicCostCheckpoint>>,
        completion: Option<EntryCompletion>,
    ) {
        self.stage_entry_transaction(
            moves,
            shuffle_after,
            discard_context,
            temporary_copy,
            atomic_cost,
            completion,
            None,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn stage_entry_transaction(
        &mut self,
        mut moves: Vec<EntryMove>,
        shuffle_after: Option<Player>,
        discard_context: Option<discard_events::DiscardContext>,
        temporary_copy: Option<Box<SpellView>>,
        atomic_cost: Option<Box<AtomicCostCheckpoint>>,
        completion: Option<EntryCompletion>,
        frozen: Option<replacements::FrozenTokenSources>,
    ) {
        if atomic_cost.is_none() && self.replay_frozen_mana_entries() {
            return;
        }
        assert!(
            self.state.entry_batch.is_none(),
            "one entry transaction at a time"
        );
        let mut named_land_effects = None;
        for movement in &mut moves {
            movement.apply_entry_prohibitions(self);
            movement.refresh_printed_entry_abilities(self, &mut named_land_effects, |m| {
                self.ghost_entry_preview(&m.replacement_preview())
            });
            let original_controller = movement.controller;
            self.replace_entry_controller(movement);
            if movement.controller != original_controller {
                movement.refresh_printed_entry_abilities(self, &mut named_land_effects, |m| {
                    self.ghost_entry_preview(&m.replacement_preview())
                });
            }
        }
        let mut captures_result = false;
        if let Some(frame) = self
            .state
            .resolving
            .as_mut()
            .and_then(|r| r.search_result.as_mut())
        {
            if frame.capture_next_entry {
                frame.capture_next_entry = false;
                frame.origin = moves.first().map(|m| m.before.reference);
                frame.entered = None;
                captures_result = true;
            } else if !frame.closed {
                captures_result = moves
                    .iter()
                    .any(|m| Some(m.before.reference) == frame.origin);
            }
        }
        let batch = EntryBatch {
            frozen,
            atomic_cost,
            temporary_copy,
            completion,
            captures_result,
            copying: true,
            offer: None,
            discard_context,
            moves: moves.into(),
            choices: Default::default(),
            next: 0,
            counter_next: 0,
            entry_bonuses_ready: false,
            counter_order: Default::default(),
            timestamp_order: Default::default(),
            timestamps_ready: false,
            resume: None,
            shuffle_after,
            replacement_resume: None,
            resume_entry: None,
            tap_events: Default::default(),
            tap_next: 0,
            keyword_choices: None,
        };
        let include_tokens = self.uncast_creature_token_entry_exile_source().is_some();
        if !next_entry_copies::rows(self).is_empty()
            || (batch
                .moves
                .iter()
                .any(|m| m.is_uncast_entry(self, include_tokens))
                && ability_world::CharacteristicWorld::exiles_uncast_creature_entries(self))
            || batch.moves.iter().any(|m| {
                entry_copies::needs_copy(self, m)
                    || entry_exiles::needs_exile(m)
                    || entry_devour::needs_devour(m)
                    || entry_choices::needs_early_object_choice(m)
                    || processor::entry_spec(m).is_some()
            })
        {
            self.state.entry_batch = Some(Box::new(batch));
        } else {
            self.initialize_entry_batch(batch);
        }
    }
    fn validate_specified_aura_attachment(&self, movement: &mut EntryMove) {
        let Some(recipient) = movement.specified_attachment else {
            return;
        };
        if movement.destination != Zone::Battlefield || movement.skipped {
            return;
        }
        movement.attachment = None;
        movement.player_attachment = None;
        let preview = self.ghost_entry_preview(&movement.replacement_preview());
        let entrant = preview.as_ref().unwrap_or(&movement.before);
        if entrant.kinds & 32 == 0 || !entrant.has_subtype("Aura") {
            return;
        }
        if entrant.kinds & (1 | crate::cards::BATTLE_KIND) == 0 {
            match recipient {
                EntryAttachmentTarget::Permanent(target)
                    if ability_world::aura_can_enchant_with_kinds(
                        &self.characteristic_query(),
                        entrant.card,
                        entrant.text_changes,
                        movement.controller,
                        entrant.colors,
                        entrant.kinds,
                        || entrant.source_mana_value,
                        || entrant.granted_subtypes,
                        target,
                    ) =>
                {
                    movement.attachment = Some(target);
                    return;
                }
                EntryAttachmentTarget::Player(player)
                    if ability_world::player_aura_can_enchant(
                        self,
                        entrant.card,
                        entrant.name,
                        movement.controller,
                        player,
                    ) =>
                {
                    movement.player_attachment = Some(player);
                    return;
                }
                _ => {}
            }
        }
        movement.reject_aura_entry();
    }

    fn batch_has_counter_replacements(&self, moves: &[EntryMove]) -> bool {
        // Every member sees the same pre-entry battlefield. Only the
        // entrant's own replacement text varies within this batch.
        let external = std::cell::LazyCell::new(|| {
            replacements::entry_kind_sensitive(self)
                || self.state.static_sources.iter().any(|&id| {
                    self.state.objects[id as usize]
                        .card
                        .replacement_effects()
                        .any(|spec| spec.replaces_permanent_counters())
                })
        });
        legality_work::rows(moves).iter().any(|m| {
            m.destination == Zone::Battlefield
                && m.counters.has_any()
                && (m.before.card.replacement_effects().next().is_some() || *external)
        })
    }

    fn initialize_entry_batch(&mut self, mut batch: EntryBatch) {
        let mut moves = std::mem::take(&mut batch.moves);
        // Freeze counter quantities before any entry payment or tap decision.
        let mut named_land_effects = None;
        for movement in &mut moves {
            movement.apply_daybound_entry(
                self.state.day_night,
                self.state.objects[movement.before.id as usize].is_card(),
                |entry| {
                    self.ghost_entry_preview(&entry.replacement_preview())
                        .is_none_or(|view| view.printed_abilities_available())
                },
            );
            if Self::can_replace_entry_controller(movement) {
                movement.refresh_printed_entry_abilities(self, &mut named_land_effects, |m| {
                    self.ghost_entry_preview(&m.replacement_preview())
                });
                self.replace_entry_controller(movement);
            }
            self.validate_specified_aura_attachment(movement);
            movement.prevent_battle_entry_attachment();
            if movement.skipped {
                continue;
            }
            movement.refresh_printed_entry_abilities(self, &mut named_land_effects, |m| {
                self.ghost_entry_preview(&m.replacement_preview())
            });
            movement.choose_battle_protector();
            if movement.destination == Zone::Battlefield
                && movement.face_down.is_none()
                && movement.kicker_count > 0
            {
                let per_kick = movement
                    .intrinsic_entry_card()
                    .map_or(0, |card| usize::from(card.entry_mill_per_kick()));
                if per_kick > 0 {
                    self.mill_without_resolution_results(
                        movement.controller,
                        per_kick * usize::from(movement.kicker_count),
                    );
                    named_land_effects = None;
                }
            }
            movement.qualify_effect_counter(self, |m| {
                self.ghost_entry_preview(&m.replacement_preview())
            });
            self.initialize_entry_counters(movement);
            if movement.destination == Zone::Battlefield {
                entry_choices::reapply_early_value_counters(self, movement);
                entry_tap::ObservableEntryEffect::apply_completed_reveal(movement);
            }
        }
        let mut tap_events = Vec::new();
        let mut group = death_entries::Group::default();
        for (index, movement) in moves.iter_mut().enumerate() {
            if movement.skipped {
                continue;
            }
            movement.choose_battle_protector();
            if movement.before.kinds & crate::cards::BATTLE_KIND != 0
                && let Some(view) = self.preview_battle_entry(movement)
            {
                movement.choose_projected_battle_protector(view.kinds, view.has_subtype("Siege"));
            }
            if movement.destination != Zone::Battlefield {
                continue;
            }
            if movement.early_entry_choice.is_none()
                && let Some(reveal) = entry_tap::EntryReveal::counter_for(movement)
                && self
                    .ghost_entry_preview(&movement.replacement_preview())
                    .is_none_or(|v| v.printed_abilities_available())
            {
                tap_events.push(EntryTapEvent {
                    index,
                    effects: Default::default(),
                    payment: None,
                    reveal: Some(reveal),
                });
            }
            let intrinsic_tapped = if movement.face_down.is_some() {
                false
            } else {
                match movement.intrinsic_entry_tapped() {
                    EntryTapped::Never => false,
                    EntryTapped::ChosenXAtMost(maximum) => movement.x <= maximum,
                    _ => self.self_entry_definition_requires_tapped(
                        movement.before.card,
                        movement.before.id,
                        movement.controller,
                    ),
                }
            };
            let frozen = batch
                .frozen
                .as_ref()
                .map(|frozen| group.get(self, &frozen.entries, movement));
            let mut effects = if let Some(rules) = frozen {
                movement.tapped |= rules.tapped;
                movement.riot = rules.riot;
                for (&kind, &amount) in &rules.bonuses {
                    movement.counters.add(kind, amount);
                }
                rules.taps.clone()
            } else {
                self.entry_tap_effects(movement)
            };
            let preview = (frozen.is_none() && movement.requires_characteristic_preview(self))
                .then(|| self.ghost_entry_preview(&movement.replacement_preview()))
                .flatten();
            let prospective_kinds = preview
                .as_ref()
                .map_or_else(|| movement.entry_kinds(), |view| view.kinds);
            if frozen.map_or_else(
                || {
                    !entry_tap::controlled_creature_attacking_entry_sources(
                        self,
                        movement.controller,
                        prospective_kinds,
                    )
                    .is_empty()
                },
                |rules| rules.attacking,
            ) {
                movement.attacking_entry_creature = true;
                if movement.attacking.is_none() {
                    movement.choose_attacking_defender = true;
                }
            }
            if movement.early_entry_choice.is_none()
                && movement.face_down.is_none()
                && let Some(kind) = entry_tap::reveal_effect(movement.intrinsic_entry_tapped())
            {
                effects.push(EntryTapEffect {
                    source: movement.before.reference,
                    intrinsic: true,
                    kind,
                });
            }
            if effects.is_empty() {
                movement.tapped |= intrinsic_tapped
                    || frozen.is_none()
                        && self.external_entry_kinds_require_tapped(
                            prospective_kinds,
                            movement.controller,
                            movement.before.card.is_basic_land(),
                            movement.entry_snow(preview.as_ref()),
                        );
            } else {
                // The incoming event retains instruction-level tapped entry;
                // intrinsic/global tapped replacements have not yet applied.
                if intrinsic_tapped {
                    effects.push(EntryTapEffect {
                        source: movement.before.reference,
                        intrinsic: true,
                        kind: EntryTapKind::Tapped,
                    });
                }
                if movement.life_paid.is_none()
                    && let EntryTapped::PayLife(cost) = movement.intrinsic_entry_tapped()
                {
                    effects.push(EntryTapEffect {
                        source: movement.before.reference,
                        intrinsic: true,
                        kind: EntryTapKind::PayLife(cost),
                    });
                }
                tap_events.push(EntryTapEvent {
                    index,
                    effects: effects.into(),
                    payment: None,
                    reveal: None,
                });
            }
        }
        // Each list starts in move order. One stable APNAP partition
        // preserves that order within each controller's choices.
        let controller_order = |&i: &usize| u128::from(moves[i].controller != self.state.active);
        linear::order(&mut tap_events, |event| controller_order(&event.index));
        let mut tapped = legality_work::table(false, moves.len());
        for event in &tap_events {
            tapped[event.index] = true;
        }
        let mut choices: Vec<_> = moves
            .iter()
            .enumerate()
            .filter(|(i, m)| {
                !m.skipped
                    && m.destination == Zone::Battlefield
                    && (m.choose_attacking_defender
                        || m.intrinsic_entry_choice().is_some()
                        || m.needs_aura_attachment()
                        || matches!(m.intrinsic_entry_tapped(), EntryTapped::PayLife(_))
                            && m.life_paid.is_none()
                            && !tapped[*i])
            })
            .map(|(i, _)| i)
            .collect();
        linear::order(&mut choices, controller_order);
        // Counter replacement choices are APNAP independently of the move order.
        // Preserve moves and existing Aura/life indices for the simultaneous commit.
        let mut counter_order = moves
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                !m.skipped && m.destination == Zone::Battlefield && m.counters.has_any()
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        linear::order(&mut counter_order, controller_order);
        let riot_grant = if batch.frozen.is_some() {
            riot::GrantRecipients::default()
        } else {
            riot::grants_riot(self)
        };
        let mut keyword_order: Vec<_> = moves
            .iter()
            .enumerate()
            .filter_map(|(i, movement)| {
                (movement.tribute_amount().is_some()
                    || movement.has_unleash()
                    || movement.riot.is_some()
                    || riot::potential(movement, riot_grant))
                .then_some(i)
            })
            .collect();
        if !keyword_order.is_empty() {
            linear::order(&mut keyword_order, controller_order);
            batch.keyword_choices = Some(Box::new(riot::ChoiceOrder {
                order: keyword_order.into(),
                tribute_first: None,
                next: 0,
            }));
        }
        batch.moves = moves;
        batch.choices = choices.into();
        batch.counter_order = counter_order.into();
        batch.tap_events = tap_events.into();
        batch.tap_next = 0;
        batch.copying = false;
        if batch.choices.is_empty()
            && batch.keyword_choices.is_none()
            && !batch.tap_events.iter().any(|event| {
                matches!(
                    event.reveal,
                    Some(entry_tap::EntryReveal::CounterIfRevealOrControl(..))
                )
            })
        {
            self.add_entry_counter_bonuses(&mut batch.moves, batch.frozen.is_some());
            batch.entry_bonuses_ready = true;
            Self::rebuild_entry_counter_order(&mut batch, self.state.active);
        }
        let counter_replacements = batch
            .frozen
            .as_ref()
            .is_some_and(|sources| sources.entries.has_counter_replacements())
            || self.batch_has_counter_replacements(&batch.moves);
        // Atomic costs must always pass through advance_entries, even when
        // there are no entry choices: that path revalidates every component
        // and rolls the entire payment back before any event is committed.
        if batch.atomic_cost.is_none()
            && batch.resume.is_none()
            && batch.choices.is_empty()
            && batch.keyword_choices.is_none()
            && !batch
                .moves
                .iter()
                .any(|movement| movement.face_down.is_some())
            && batch.tap_events.is_empty()
            && !counter_replacements
            && !self.entry_needs_timestamp_choice(&batch)
        {
            self.commit_entries(batch);
        } else {
            self.state.entry_batch = Some(Box::new(batch));
        }
    }

    /// Copy replacements have determined the effective face. Do not introduce
    /// the other simultaneously entering objects into this replacement world.
    fn replace_uncast_creature_entries(&mut self) {
        let Some(batch) = &self.state.entry_batch else {
            return;
        };
        let include_tokens = self.uncast_creature_token_entry_exile_source().is_some();
        if !batch
            .moves
            .iter()
            .any(|m| m.is_uncast_entry(self, include_tokens))
            || !ability_world::CharacteristicWorld::exiles_uncast_creature_entries(self)
        {
            return;
        }
        let replacements: Vec<_> = batch
            .moves
            .iter()
            .enumerate()
            .filter(|(_, movement)| {
                movement.is_uncast_entry(self, include_tokens)
                    && !entry_devour::needs_devour(movement)
                    && self.uncast_entry_is_projected_creature(movement)
            })
            .map(|(index, _)| index)
            .collect();
        for index in replacements {
            self.apply_uncast_creature_entry_exile(index);
        }
    }

    pub(super) fn apply_uncast_creature_entry_exile(&mut self, index: usize) {
        let movement = &self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves[index];
        let before = movement
            .source_before
            .as_deref()
            .unwrap_or(&movement.before)
            .clone();
        let mut rules = self.freeze_zone_rules(&before, Zone::Battlefield, None);
        rules.prevalidated_entry = true;
        rules.exile_on_entry = true;
        let plan = self.plan_zone_move(&before, Zone::Battlefield, rules);
        let movement = &mut self
            .state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .moves[index];
        movement.destination = plan.destination;
        movement.skipped = plan.prevented;
        movement.zone_plan = Some(plan);
        movement.entry_replacement_selected = false;
    }

    pub(super) fn uncast_entry_is_projected_creature(&self, movement: &EntryMove) -> bool {
        let mut preview = movement.replacement_preview();
        preview.apply_daybound_entry(self.state.day_night, true, |entry| {
            self.ghost_entry_preview(entry)
                .is_none_or(|view| view.printed_abilities_available())
        });
        self.initialize_entry_counters(&mut preview);
        entry_choices::reapply_early_value_counters(self, &mut preview);
        entry_tap::ObservableEntryEffect::apply_completed_reveal(&mut preview);
        self.ghost_entry_preview(&preview)
            .map_or_else(|| preview.entry_kinds() & 1 != 0, |view| view.is_creature())
    }
    fn initialize_entry_counters(&self, movement: &mut EntryMove) {
        if movement.intrinsic_entry_card().is_none() {
            movement.counters = movement.abilityless_entry_counters();
            Self::add_entry_copy_counters(movement);
            entry_choices::add_entry_return_counter(movement);
            processor::add_entry_counters(movement);
            return;
        }
        movement.counters = self.pre_entry_counters_with_payment(
            &movement.before,
            movement.destination,
            Some(movement),
        );
        if movement.destination == Zone::Battlefield && movement.battle_protector.is_none() {
            movement
                .counters
                .remove(CounterKind::Defense, movement.before.card.printed_defense())
                .or_rollback("missing printed defense counters");
        }
        if let Some(spec) = movement.before.card.entry_exile_counters()
            && let Some(preparation) = &movement.exile_preparation
        {
            movement.counters.add(
                spec.kind,
                (preparation.exiled.len() as u64)
                    .checked_mul(u64::from(spec.per_card))
                    .capacity("entry exile counters"),
            );
        }
        movement
            .counters
            .add(CounterKind::PlusOne, entry_devour::entry_counters(movement));
        entry_choices::add_entry_return_counter(movement);
        processor::add_entry_counters(movement);
        self.apply_cast_entry_counters(movement);
        if movement.destination == Zone::Battlefield && movement.cast_origin.is_some() {
            for &(kind, amount) in movement.before.card.cast_entry_counters() {
                movement.counters.add(kind, amount);
            }
        }
        if movement.destination == Zone::Battlefield
            && movement.cast_origin == Some(Zone::Graveyard)
        {
            for &(kind, amount) in movement.before.card.graveyard_cast_entry_counters() {
                movement.counters.add(kind, amount);
            }
        }
        if movement.destination == Zone::Battlefield {
            for (kind, amount) in movement.surrounding_entry_counters() {
                movement.counters.add(kind, amount);
            }
        }
        if movement.destination == Zone::Battlefield && movement.cast_origin == Some(Zone::Hand) {
            for &(kind, amount) in movement.before.card.hand_cast_entry_counters() {
                movement.counters.add(kind, amount);
            }
        }
        if movement.before.card.x_entry_counters() && movement.destination == Zone::Battlefield {
            movement
                .counters
                .add(CounterKind::PlusOne, u64::from(movement.x));
        }
        if movement.kicker_count > 0 && movement.destination == Zone::Battlefield {
            movement.counters.add(
                CounterKind::PlusOne,
                u64::from(movement.before.card.kicked_entry_counters())
                    * u64::from(movement.kicker_count),
            );
        }
        Self::add_entry_copy_counters(movement);
    }
    fn add_entry_copy_counters(movement: &mut EntryMove) {
        if let Some(preparation) = &movement.copy_preparation {
            for kind in CounterKind::ALL {
                let amount = preparation.entry_counters.get(kind);
                if amount != 0 {
                    movement.counters.add(kind, amount);
                }
            }
        }
    }
    pub(super) fn has_entry_counter_replacements(&self, card: Card) -> bool {
        card.entry_reveal_counter().is_some()
            || card
                .replacement_effects()
                .any(|spec| matches!(spec, ReplacementSpec::SelfCounters { .. }))
            || self.state.roles.as_ref().is_some_and(|r| {
                r.next_enchantment_creature_entry_counters != [0; 2]
                    || r.creature_flash_and_entry_counters != [0; 2]
                    || r.creature_entry_counters_this_turn != [0; 2]
            })
            || self.has_entry_counter_provider()
            || (card.enters_counters().total() > 0
                || !card.entry_counter_rules().is_empty()
                || card.x_complement_entry_counters().is_some()
                || card.devour().is_some())
                && (replacements::entry_kind_sensitive(self)
                    || card
                        .replacement_effects()
                        .any(|spec| spec.replaces_permanent_counters())
                    || self.state.static_sources.iter().any(|&id| {
                        self.state.objects[id as usize]
                            .card
                            .replacement_effects()
                            .any(|spec| spec.replaces_permanent_counters())
                    }))
    }
    pub(super) fn copiable_entry_counters(before: &ObjectView) -> Counters {
        let mut counters = before.card.enters_counters();
        if let Some(loyalty) = before
            .copy_recipe
            .filter(|recipe| recipe.kinds() & 64 != 0)
            .and_then(|recipe| recipe.starting_loyalty)
        {
            counters.loyalty = loyalty;
        }
        counters
    }

    /// Raw entries have no staged entry record. Sample existing player Aura
    /// removal before performing an intrinsic entry replacement.
    pub(super) fn enchanted_player_blanks_entry(
        &self,
        controller: Player,
        movement: impl FnOnce() -> EntryMove,
    ) -> bool {
        if self
            .state
            .roles
            .as_ref()
            .is_none_or(|roles| roles.ability_removal_sources.is_empty())
        {
            return false;
        }
        let removers = ability_evaluation::named_land_effects(self);
        if !removers.removes_enchanted_player_creatures(controller) {
            return false;
        }
        let mut movement = movement();
        movement.controller = controller;
        if movement.entry_kinds() & 1 != 0
            && movement.before.card.static_ability_groups().is_empty()
            && removers.uncontested_enchanted_player_removal(controller)
            && !movement.requires_characteristic_preview(self)
        {
            return true;
        }
        self.ghost_entry_preview(&movement.replacement_preview())
            .is_some_and(|entrant| entrant.is_creature() && !entrant.printed_abilities_available())
    }

    pub(super) fn pre_entry_counters(&self, before: &ObjectView, destination: Zone) -> Counters {
        let counters = self.pre_entry_counters_with_payment(before, destination, None);
        if destination == Zone::Battlefield
            && counters.has_any()
            && self.enchanted_player_blanks_entry(before.controller, || {
                EntryMove::from_view(before.clone(), destination, false)
            })
        {
            Counters::default()
        } else {
            counters
        }
    }

    fn pre_entry_counters_with_payment(
        &self,
        before: &ObjectView,
        destination: Zone,
        movement: Option<&EntryMove>,
    ) -> Counters {
        if destination != Zone::Battlefield {
            return Counters::default();
        }
        let payment = movement.and_then(|movement| movement.cast_payment);
        let controller = movement.map_or(before.controller, |movement| movement.controller);
        let x = movement.map_or(0, |movement| movement.x);
        let mut counters = Self::copiable_entry_counters(before);
        if let Some((kind, maximum)) = before.card.x_complement_entry_counters() {
            counters.add(kind, u64::from(maximum.saturating_sub(x)));
        }
        for rule in before.card.entry_counter_rules() {
            if self.step_guard(rule.guard, controller, before.reference, before.tapped) {
                let amount = match rule.amount {
                    EntryCounterAmount::ControlledCreatureDeaths => {
                        self.state.players[controller.index()].controlled_creatures_died_this_turn
                    }
                    EntryCounterAmount::GreatestOtherCreaturePower => self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(id, o)| {
                            o.zone == Zone::Battlefield
                                && o.controller == controller
                                && *id as CardId != before.id
                                && self.current_kinds(*id as CardId) & 1 != 0
                        })
                        .map(|(id, _)| self.stats(id as CardId).power)
                        .max()
                        .unwrap_or(0)
                        .max(0)
                        .try_into()
                        .capacity("entry power exhausted"),
                    EntryCounterAmount::ControlledPlaneswalkerLoyalty => {
                        self.controlled_planeswalker_loyalty(controller)
                    }
                    EntryCounterAmount::ColorsSpent => {
                        payment.map_or(0, |p| (0..5).filter(|&i| p[i] > 0).count() as u64)
                    }
                    EntryCounterAmount::ColorsSpentKind(kind) => {
                        counters.add(
                            kind,
                            payment.map_or(0, |p| (0..5).filter(|&i| p[i] > 0).count() as u64),
                        );
                        continue;
                    }
                    EntryCounterAmount::CastPayment(quantity) => quantity.counters(payment),
                    EntryCounterAmount::ManaSpent => {
                        payment.map_or(0, |mana| mana.into_iter().map(u64::from).sum())
                    }
                    EntryCounterAmount::PerConvokingCreature(n) => movement
                        .and_then(|movement| movement.convokers.as_ref())
                        .map_or(0, |objects| objects.len() as u64)
                        .checked_mul(u64::from(n))
                        .capacity("entry counter amount exhausted"),
                    EntryCounterAmount::IfEscaped { escaped, otherwise } => u64::from(
                        if movement
                            .and_then(|m| m.cast_event.as_ref())
                            .is_some_and(|cast| cast.escaped)
                        {
                            escaped
                        } else {
                            otherwise
                        },
                    ),
                    EntryCounterAmount::IfNotCastOrZero(n) => {
                        if payment.is_none_or(|p| p == [0; 6]) {
                            u64::from(n)
                        } else {
                            0
                        }
                    }
                    EntryCounterAmount::Fixed(n) => u64::from(n),
                    EntryCounterAmount::ChosenX(kind) => {
                        counters.add(kind, u64::from(x));
                        continue;
                    }
                    EntryCounterAmount::FixedCounters(amounts) => {
                        for &(kind, amount) in amounts {
                            counters.add(kind, amount);
                        }
                        continue;
                    }
                    EntryCounterAmount::WebSlingingReturnedManaValue => movement
                        .and_then(|movement| movement.cast_event.as_deref())
                        .and_then(|cast| cast.web_slinging_return_mana_value)
                        .unwrap_or(0),
                    EntryCounterAmount::IfCastWithRevealedOrControlledSubtype(amount) => {
                        if movement
                            .is_some_and(|entry| entry.cast_with_revealed_or_controlled_subtype)
                        {
                            u64::from(amount)
                        } else {
                            0
                        }
                    }
                    EntryCounterAmount::StatIfKicked(_)
                        if movement.is_none_or(|m| m.kicker_count == 0) =>
                    {
                        continue;
                    }
                    EntryCounterAmount::Stat(value)
                    | EntryCounterAmount::StatIfKicked(value)
                    | EntryCounterAmount::NamedStat { value, .. } => {
                        let amount = u64::try_from(
                            self.stat_value(value, before.reference, controller).max(0),
                        )
                        .capacity("entry counter amount exhausted");
                        if let EntryCounterAmount::NamedStat { kind, .. } = rule.amount {
                            counters.add(kind, amount);
                            continue;
                        }
                        amount
                    }
                };
                counters.add(CounterKind::PlusOne, amount);
            }
        }
        counters
    }
    pub(super) fn commit_entries(&mut self, mut batch: EntryBatch) {
        for movement in &mut batch.moves {
            self.validate_specified_aura_attachment(movement);
            movement.establishes_day = self.state.day_night.is_none()
                && movement.establishes_day_on_entry(|entry| self.ghost_entry_preview(entry));
            movement.entry_emblem =
                movement.emblem_on_entry(|entry| self.ghost_entry_preview(entry));
            if movement.skipped
                && let Some(origin) = movement.face_down.and_then(|face| face.obscured_origin)
            {
                self.finish_hidden_card_identity(
                    origin,
                    movement.before.reference,
                    movement.before.zone,
                    false,
                );
            }
            if movement.skipped
                && movement.before.zone == Zone::Outside
                && movement.before.is_token()
            {
                self.release_unentered_copy(movement.before.reference);
            }
        }
        let mut timestamp_order = batch.timestamp_order.clone();
        if !batch.timestamps_ready {
            // No group has multiple objects, so APNAP determines the order uniquely.
            assert!(!self.entry_needs_timestamp_choice(&batch));
            timestamp_order = self.entry_timestamp_indices(&batch).into();
        }
        batch.timestamp_order = timestamp_order.clone();
        batch.timestamps_ready = true;
        self.record_cast_mana_entries(&batch);
        let hand_cards: Vec<_> = Self::hand_entry_order(&batch, self.state.active)
            .iter()
            .map(|&i| batch.moves[i].before.id)
            .collect();
        if !hand_cards.is_empty() {
            self.state.hand_size.get_or_insert_default().deferred = true;
        }
        let timestamp_cards: Vec<_> = timestamp_order
            .iter()
            .filter(|&&i| Self::entry_has_timestamp(&batch.moves[i]))
            .map(|&i| batch.moves[i].before.id)
            .collect();
        if !timestamp_cards.is_empty() {
            self.state
                .roles
                .get_or_insert_with(Default::default)
                .deferred_timestamps = true;
        }
        // Apply quantities captured before this event's replacement choices.
        // No incoming permanent or same-event life payment changes those values.
        let returned_toughness = match batch.completion {
            Some(EntryCompletion::GainReturnedToughness(player)) => {
                let before = &batch.moves[0].before;
                Some((player, before.reference, before.toughness))
            }
            _ => None,
        };
        let equipment_origin = batch
            .moves
            .iter()
            .find(|m| m.equipment_after)
            .map(|m| m.before.reference);
        let moves: Vec<_> = batch
            .moves
            .into_iter()
            .filter(|m| !m.skipped)
            .map(|m| {
                // Impossible Aura entry can redirect an already staged move.
                let counters = if m.destination == Zone::Battlefield {
                    m.counters.clone()
                } else {
                    Counters::default()
                };
                (m, counters)
            })
            .collect();
        let returned_hand_observers = if moves
            .iter()
            .any(|(m, _)| m.before.zone == Zone::Battlefield && m.destination == Zone::Hand)
        {
            self.freeze_returned_hand_observers()
        } else {
            None
        };
        let graveyard_observers = if moves.iter().any(|(m, _)| m.before.zone == Zone::Graveyard) {
            self.freeze_graveyard_observers()
        } else if moves
            .iter()
            .any(|(m, _)| m.before.zone == Zone::Battlefield)
        {
            self.freeze_exile_batch_observers()
        } else {
            None
        };
        let battlefield_departure = moves
            .iter()
            .any(|(m, _)| m.before.zone == Zone::Battlefield)
            .then(|| {
                self.freeze_battlefield_departure_observers(moves.iter().map(|(movement, _)| {
                    movement
                        .source_before
                        .as_deref()
                        .unwrap_or(&movement.before)
                        .reference
                }))
            })
            .flatten();
        self.capture_event_object_facts(moves.iter().map(|(movement, _)| {
            movement
                .source_before
                .as_deref()
                .unwrap_or(&movement.before)
        }));
        self.capture_source_quantities(moves.iter().map(|(movement, _)| {
            movement
                .source_before
                .as_deref()
                .unwrap_or(&movement.before)
        }));
        let control_watch = self.freeze_control_watch();
        let mut events = Vec::new();
        let mut post_counter_results = Vec::new();
        let mut attachments = Vec::new();
        let mut role_results = Vec::new();
        let mut suspect_results = Vec::new();
        let mut life_results = Vec::new();
        let mut equipment_on_entry = Vec::new();
        let mut equipment_results = Vec::new();
        let mut keyword_results = Vec::new();
        let mut kicked_keywords = Vec::new();
        let mut riot_haste = Vec::new();
        let mut ability_results = Vec::new();
        let mut return_ability_results = Vec::new();
        let mut skeleton_results = Vec::new();
        let mut attack_trigger_results = Vec::new();
        let mut blocking_entries = Vec::new();
        let mut food_results = Vec::new();
        let mut treasure_results = Vec::new();
        let mut artifact_results = Vec::new();
        let mut enchantment_results = Vec::new();
        let mut animation_results = Vec::new();
        let mut ghost_results = Vec::new();
        let mut copy_results = Vec::new();
        let mut copy_exile_results = Vec::new();
        let mut played_lands = Vec::new();
        for (movement, counters) in moves {
            let cast_marker = movement.cast_marker();
            let chosen_riot_haste = movement.has_riot_haste();
            let equipment_attachment = movement.equipment_attachment();
            let entering_face = movement
                .copy_preparation
                .as_ref()
                .and_then(|copy| copy.entering_face)
                .or_else(|| {
                    movement
                        .source_before
                        .as_ref()
                        .map(|_| movement.before.card)
                });
            let before_battle = movement.before.kinds & crate::cards::BATTLE_KIND != 0;
            let manifest_face = movement.before.card;
            let mut before = movement.source_before.map_or(movement.before, |v| *v);
            let plan = movement
                .zone_plan
                .clone()
                .filter(|plan| plan.destination == movement.destination)
                .unwrap_or_else(|| {
                    let mut rules = self.freeze_zone_rules(&before, movement.destination, None);
                    rules.prevalidated_entry = true;
                    self.plan_zone_move(&before, movement.destination, rules)
                });
            if movement.face_down.is_some() {
                if plan.destination == Zone::Battlefield {
                    self.state.objects[before.id as usize].card = manifest_face;
                } else {
                    before = self.object_view(before.id);
                }
            }
            let mut event = self.commit_planned_zone_move(
                before,
                plan,
                movement.tapped,
                counters,
                EntryIdentity {
                    tribute: movement.tribute,
                    kicked: movement.kicker_count != 0,
                    controller: Some(movement.controller),
                    establishes_day: movement.establishes_day,
                    entry_emblem: movement.entry_emblem,
                    face: entering_face,
                    copy: movement
                        .copy_preparation
                        .as_ref()
                        .and_then(|copy| copy.recipe),
                    choice: movement.choice,
                    meld: movement.meld.as_deref().copied(),
                },
                ZoneObservers {
                    graveyard: graveyard_observers.clone(),
                    returned_hand: returned_hand_observers.clone(),
                    battlefield_departure: battlefield_departure.clone(),
                    ..ZoneObservers::default()
                },
            );
            event.token_created = movement.token_creation && event.moved;
            if let Some(origin) = movement.face_down.and_then(|face| face.obscured_origin) {
                self.finish_hidden_card_identity(
                    origin,
                    event.before.reference,
                    event.before.zone,
                    event.moved,
                );
            }
            if event.moved && event.destination == Zone::Battlefield {
                let object = &mut self.state.objects[event.after.card as usize];
                object.cast_marker = cast_marker;
                object.attached_to_player = movement.player_attachment;
                if movement.delved_keywords != Keywords::NONE {
                    self.state
                        .roles
                        .get_or_insert_default()
                        .record_delved_keywords(event.after, movement.delved_keywords);
                }
                if movement
                    .copy_preparation
                    .as_ref()
                    .is_some_and(|copy| copy.recipe.is_some())
                {
                    copy_results.push(event.after);
                    if let Some(exile) = movement
                        .copy_preparation
                        .as_ref()
                        .and_then(|copy| copy.exile)
                    {
                        copy_exile_results.push((event.after, movement.controller, exile));
                    }
                }
                if let Some(preparation) = &movement.exile_preparation {
                    let ability_origin = self.copy_ability_origin(event.after);
                    for &exiled in &preparation.exiled {
                        if self.is_exact_face_up_exile_card(exiled) {
                            self.link_exile_to_ability(event.after, ability_origin, exiled);
                        }
                    }
                }
                if let Some(materials) = movement.craft_materials.as_deref() {
                    self.register_craft_materials(event.after, materials);
                }
                if movement.uses_next_enchantment_creature_counters {
                    self.state
                        .roles
                        .as_mut()
                        .or_rollback("active entry bonus")
                        .next_enchantment_creature_entry_counters[movement.controller.index()] = 0;
                }
                if movement.exile_on_exit {
                    self.mark_exile_on_exit(event.after);
                }
                if let Some(item) = &movement.delayed_return_exile {
                    self.register_delayed_return_exile(item, event.after);
                }
                if let Some(protector) = movement.battle_protector {
                    self.set_battle_protector(event.after, protector);
                } else if before_battle {
                    self.clear_battle_protector(event.after);
                }
            }
            if event.moved
                && event.destination == Zone::Battlefield
                && let Some((player, amounts)) = movement.post_entry_counters
            {
                let mut amount = Counters::default();
                for &(kind, n) in amounts {
                    amount.add(kind, n);
                }
                post_counter_results.push((event.after, amount, player));
            }
            if event.moved
                && event.destination == Zone::Battlefield
                && let Some(face_down) = movement.face_down
            {
                let known_to = self.face_down_knowledge_mask(movement.controller);
                let state = self.state.manifest.get_or_insert_with(Default::default);
                state.permanents.push(manifest::FaceDownPermanent {
                    object: event.after,
                    underlying: face_down.physical,
                    cause: face_down.cause,
                    known: face_down.known,
                    known_to,
                });
                if let Some(choice) = state
                    .choices
                    .iter_mut()
                    .find(|choice| choice.selected == Some(event.before.reference))
                {
                    choice.result = Some(event.after);
                }
                if let Some(recipe) = movement
                    .copy_preparation
                    .as_ref()
                    .and_then(|p| p.masked_recipe.as_deref())
                {
                    // The manifest record alone owns the hidden identity.
                    // Copy metadata remains public even under another component.
                    self.install_entry_copy(event.after, face_down.cause.definition(), *recipe);
                }
            }
            if event.moved
                && event.destination == Zone::Battlefield
                && let Some((kind, source)) = movement.return_modification
            {
                match kind {
                    ReturnKind::WithoutAbilities => {
                        return_ability_results.push((event.after, source));
                    }
                    ReturnKind::SkeletonWithoutAbilities => {
                        skeleton_results.push((event.after, source));
                    }
                    ReturnKind::Treasure => {
                        treasure_results.push((event.after, source, movement.controller));
                    }
                    _ => self.apply_return_modification(event.after, kind, source),
                }
            }
            if event.moved
                && event.destination == Zone::Battlefield
                && let Some(definition) = movement.food_return
            {
                food_results.push((event.after, definition));
            }
            if event.moved
                && event.destination == Zone::Battlefield
                && let Some(animation) = movement.animation
            {
                animation_results.push((event.after, animation));
            }
            if event.moved && event.destination == Zone::Battlefield && movement.artifact_return {
                artifact_results.push(event.after);
            }
            if event.moved && event.destination == Zone::Battlefield && movement.enchantment_return
            {
                enchantment_results.push((event.after, movement.returned_aura));
            }
            if event.moved
                && event.destination == Zone::Battlefield
                && let Some(source) = movement.ghost_vacuum_after
            {
                ghost_results.push((event.after, source));
            }
            event.cast_event = movement.cast_event;
            event.cast_with_revealed_or_controlled_subtype =
                movement.cast_with_revealed_or_controlled_subtype;
            event.convokers = movement.convokers;
            if event.moved && event.destination == Zone::Battlefield && movement.sneak_paid {
                self.record_sneak_entry(event.after);
            }
            event.was_cast = movement.cast_origin.is_some();
            event.cast_origin = movement.cast_origin;
            if event.moved && event.destination == Zone::Battlefield {
                let object = &mut self.state.objects[event.after.card as usize];
                object.entered_from_cast_spell = event.was_cast;
            }
            event.evoked = movement.evoked;
            event.spectacle = movement.spectacle;
            event.surged = movement.surged;
            if event.moved
                && event.destination == Zone::Battlefield
                && !movement.linked_cast_exile.is_empty()
                && self.state.objects[event.after.card as usize].card == event.before.card
            {
                // CR 607.2q links only the actual spell's paid exile to this entry.
                let origin = self.copy_ability_origin(event.after);
                for &exiled in &movement.linked_cast_exile {
                    if self.object_ref(exiled.card) == exiled
                        && self.state.objects[exiled.card as usize].zone == Zone::Exile
                    {
                        self.link_exile_to_ability(event.after, origin, exiled);
                    }
                }
            }
            event.offspring_paid = movement.offspring_paid;
            event.kicked = movement.kicker_count > 0;
            event.kicker_count = movement.kicker_count;
            if event.moved && event.destination == Zone::Battlefield {
                event.gift = movement.gift.clone();
            }
            event.bargained = movement.bargained;
            event.x = movement.x;
            event.evidence_collected = movement.evidence_collected;
            if event.moved {
                if event.destination == Zone::Battlefield && event.kicked {
                    let keywords = event.before.card.kicked_entry_keywords();
                    if keywords != Keywords::NONE {
                        kicked_keywords.push((event.after, keywords));
                    }
                }
                if event.destination == Zone::Battlefield && chosen_riot_haste {
                    riot_haste.push(event.after);
                }
                if event.destination == Zone::Battlefield
                    && let Some((source, keywords)) = movement.keywords_after
                {
                    keyword_results.push((
                        event.after,
                        source,
                        keywords,
                        movement.keywords_after_permanent,
                    ));
                }
                if event.destination == Zone::Battlefield
                    && let Some(grant) = movement.attack_trigger_after
                {
                    attack_trigger_results.push((event.after, grant));
                }
                if event.destination == Zone::Battlefield
                    && let Some(source) = movement.blank_with_haste_after
                {
                    ability_results.push((event.after, source));
                }
                if event.destination == Zone::Battlefield
                    && let Some(attachment) = equipment_attachment
                {
                    match attachment {
                        EquipmentAttachment::AsEnters(recipient) => {
                            equipment_on_entry.push((event.after, recipient));
                        }
                        EquipmentAttachment::AfterEntry(recipient) => {
                            equipment_results.push((event.after, recipient));
                        }
                    }
                }
                if event.destination == Zone::Battlefield
                    && let Some((controller, subtype, amount)) = movement.life_bonus
                {
                    life_results.push((event.after, controller, subtype, amount));
                }
                if event.destination == Zone::Battlefield && movement.suspect_after {
                    suspect_results.push(event.after);
                }
                if event.destination == Zone::Battlefield
                    && let Some((token, creator)) = movement.role_after
                {
                    role_results.push((creator, token, event.after));
                }
                if event.destination == Zone::Battlefield
                    && let Some(attacker) = movement.blocking
                {
                    blocking_entries.push((event.after, attacker));
                }
                if event.destination == Zone::Battlefield
                    && let Some(defender) = movement.attacking
                    && self.is_creature(event.after.card)
                    && self.current_kinds(event.after.card) & crate::cards::BATTLE_KIND == 0
                    && self.attacking_return_combat(movement.controller)
                    && match defender {
                        CombatDefender::Player(p) => p == movement.controller.other(),
                        CombatDefender::Battle(r) => {
                            self.battle_can_be_attacked_by(r, movement.controller)
                        }
                        CombatDefender::Planeswalker(r) => {
                            self.on_battlefield(r.card)
                                && self.object_ref(r.card) == r
                                && self.state.objects[r.card as usize].controller
                                    == movement.controller.other()
                                && self.current_kinds(r.card) & 64 != 0
                        }
                    }
                {
                    self.state.attack_declared = true;
                    self.state.attackers.push(Attacker {
                        card: event.after.card,
                        defender: Some(defender),
                        blocked: false,
                    });
                }

                if event.destination == Zone::Battlefield
                    && let Some(target) = movement.attachment
                {
                    attachments.push((event.after, target));
                    if let Some(recipe) = movement.attachment_copy {
                        self.record_chosen_attachment_copy(event.after, *recipe);
                    }
                }
                if movement.reveal_hand && event.destination == Zone::Hand {
                    self.state.known_hand.push(event.after);
                }
            }
            if let Some(controller) = movement.warp_controller
                && event.moved
                && event.destination == Zone::Battlefield
            {
                self.register_warp_exile(&event, controller);
            }
            if let Some(player) = movement.exile_free_until_end
                && event.moved
                && event.destination == Zone::Exile
            {
                self.grant_exile_free_permission_until_end(player, event.after);
            }
            if movement.played_land && event.moved {
                played_lands.push((
                    movement.controller,
                    event.after,
                    event.before.zone,
                    event.before.owner,
                    self.links_before_play(&event.before),
                ));
            }
            events.push(event);
        }
        // Defer only fixed Role cohort timestamps until the surrounding entry
        // timestamp finalization has finished; that phase may defer to zero or
        // retimestamp individual keyword-counter entrants.
        let mut fixed_role_attachments = Vec::new();
        // Continuous attachment effects already exist when entry events inspect the world.
        for (source, target) in attachments {
            self.state.objects[source.card as usize].attached_to = Some(target);
            self.retimestamp_live_static_source(source);
            if self.state.objects[source.card as usize]
                .card
                .role()
                .is_some()
            {
                let object = &self.state.objects[source.card as usize];
                if object.is_token() && object.copy_kind == CopyKind::None {
                    fixed_role_attachments.push((source, target));
                } else {
                    let timestamp = self.next_role_timestamp();
                    self.record_role(source, target, timestamp);
                }
            }
        }
        if !timestamp_cards.is_empty() {
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .deferred_timestamps = false;
            for id in timestamp_cards {
                if let Some(event) = events
                    .iter()
                    .find(|e| e.before.id == id && e.moved && e.destination == Zone::Battlefield)
                {
                    self.assign_static_source_timestamp(event.after);
                    self.apply_chosen_attachment_copy(event.after);
                }
            }
        }
        // As on the direct factory path, simultaneously attached fixed Roles
        // share their survivor-choice timestamp. Assign it after all deferred
        // sources (including a Role's own keyword counters), before observers.
        if !fixed_role_attachments.is_empty() {
            let timestamp = self.next_role_timestamp();
            for (source, target) in fixed_role_attachments {
                self.record_role(source, target, timestamp);
            }
        }
        if !hand_cards.is_empty() {
            self.state
                .hand_size
                .as_mut()
                .or_rollback("hand size")
                .deferred = false;
            for id in hand_cards {
                if let Some(event) = events
                    .iter()
                    .find(|e| e.before.id == id && e.moved && e.destination == Zone::Battlefield)
                {
                    self.retimestamp_hand_size_source(event.after);
                }
            }
        }
        for source in copy_results {
            self.renew_copy_grant_origin(source, true);
        }
        if !ghost_results.is_empty() {
            let timestamp = self.next_role_timestamp();
            let roles = self.state.roles.get_or_insert_with(Default::default);
            for (recipient, source) in ghost_results {
                roles
                    .creature_types
                    .push(subtypes::CreatureTypesEffectView {
                        recipient,
                        source,
                        types: &["Spirit"],
                        additional: true,
                        until_cleanup: false,
                        timestamp,
                    });
                roles.base_stats.push(base_stats::BaseStatsEffectView {
                    recipient,
                    source,
                    power: Some(1),
                    toughness: Some(1),
                    timestamp,
                    static_source: false,
                    permanent: true,
                    expires_at_next_turn_of: None,
                });
            }
        }
        // CR613.7n: entrant own statics receive earlier relative timestamps
        // than the surrounding as-entry continuous effect. All forms exist
        // before the one simultaneous event batch freezes entry observers.
        for (recipient, definition) in food_results {
            self.apply_food_return(recipient, definition);
        }
        for (recipient, source, controller) in treasure_results {
            self.state
                .roles
                .get_or_insert_default()
                .grant_returned_treasure(recipient, source, controller);
        }
        for (recipient, source) in skeleton_results {
            return_links::apply_skeleton_return(
                self.state.roles.get_or_insert_with(Default::default),
                recipient,
                source,
            );
        }
        for (recipient, animation) in animation_results {
            self.change_object_form(
                recipient,
                *animation,
                characteristic_layers::AnimationTypeMode::AddCreature,
            );
        }
        for recipient in artifact_results {
            let timestamp = self.next_role_timestamp();
            self.state.roles.get_or_insert_default().animations.push(
                characteristic_layers::artifact_noncreature_form(recipient, timestamp),
            );
        }
        for (recipient, returned_aura) in enchantment_results {
            let timestamp = self.next_role_timestamp();
            let roles = self.state.roles.get_or_insert_default();
            roles
                .animations
                .push(characteristic_layers::enchantment_noncreature_form(
                    recipient, timestamp,
                ));
            if let Some((definition, spec)) = returned_aura {
                returned_auras::install(
                    roles,
                    &mut self.state.attachment_sources,
                    recipient,
                    timestamp,
                    definition,
                    spec,
                );
                if let returned_auras::Spec::ControlledCreature { activation } = spec {
                    self.grant_recipient_ability(
                        recipient,
                        definition,
                        SelfGrantedAbilityKind::Activated {
                            ability: activation,
                        },
                        timestamp,
                        None,
                    );
                }
            }
        }
        // Entry-time keywords are in force for the entry event, independent
        // of whether the accompanying counter placement was replaced.
        for (recipient, keywords) in kicked_keywords {
            self.grant_keyword_effects_for_incarnation(&[recipient.card], recipient, keywords);
        }
        // Riot haste exists on arrival and has its own timestamp and exact recipient.
        for recipient in riot_haste {
            self.state
                .roles
                .get_or_insert_with(Default::default)
                .grant_riot_haste(recipient);
        }
        self.refresh_controllers_after(Some(control_watch));
        self.bind_returned_enlist_contributors(&events);
        for (entrant, controller, exile) in copy_exile_results {
            self.queue_entry_copy_exile(entrant, controller, exile);
        }
        if let Some(item) = &batch.temporary_copy {
            let tokens = events
                .iter()
                .filter(|e| e.moved && e.destination == Zone::Battlefield)
                .map(|e| e.after)
                .collect::<Vec<_>>();
            if !tokens.is_empty() {
                self.finish_temporary_copy(item, tokens);
            }
        }
        if let Some(origin) = equipment_origin {
            self.capture_return_attachment_entry(origin, &events);
        }
        self.capture_selected_library_entry(&events);
        if batch.captures_result {
            self.capture_search_result_entry(&events);
        }
        self.capture_returned_explorer(&events);
        if matches!(
            batch.completion,
            Some(EntryCompletion::ExiledTypeReplacements)
        ) {
            self.remember_exiled_type_receipts(
                events
                    .iter()
                    .filter(|event| event.moved && event.destination == Zone::Exile)
                    .map(|event| exiled_type_replacements::ExileReceipt {
                        exiled: event.after,
                        controller: event.before.controller,
                        kinds: event.before.kinds,
                    })
                    .collect(),
            );
        }
        if let Some(EntryCompletion::CounterExiledCards(kind)) = batch.completion {
            let arrivals = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Exile)
                .flat_map(ZoneChange::objects_after);
            for object in arrivals {
                let card = &self.state.objects[object.card as usize];
                if card.zone == Zone::Exile
                    && card.is_card()
                    && self.object_ref(object.card) == object
                {
                    self.add_counter(object.card, kind, 1);
                }
            }
        }
        if let Some(EntryCompletion::RememberMovesTo(destination)) = batch.completion {
            let count = events
                .iter()
                .filter(|event| event.moved && event.destination == destination)
                .count();
            self.state.active_resolution_mut().moved_count =
                Some(u64::try_from(count).capacity("move count exhausted"));
        }
        if let Some(EntryCompletion::RememberPermanents) = batch.completion {
            let entered = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Battlefield)
                .map(|event| event.after)
                .collect::<Vec<_>>();
            self.state.active_resolution_mut().remembered_objects =
                (!entered.is_empty()).then(|| entered.into());
        }
        if let Some(EntryCompletion::RememberMovedObjectsTo(destination)) = batch.completion {
            self.state.active_resolution_mut().milled = events
                .iter()
                .filter(|event| event.moved && event.destination == destination)
                .map(|event| event.after)
                .collect();
        }
        if let Some(EntryCompletion::Cleanup(packet)) = &batch.completion {
            let recipients = events
                .iter()
                .filter(|event| event.moved && event.destination == Zone::Battlefield)
                .map(|event| event.after);
            match packet.action {
                EntryCleanup::TemporaryStatsThenSacrifice(stats) => {
                    let recipients: Vec<_> = recipients.collect();
                    for recipient in &recipients {
                        if self.on_battlefield(recipient.card)
                            && self.object_ref(recipient.card) == *recipient
                        {
                            self.state.objects[recipient.card as usize].growth += stats;
                        }
                    }
                    self.register_delayed_token_cleanup(
                        &packet.item,
                        recipients,
                        temporary_tokens::TokenCleanup::NextEndStepSacrifice,
                    );
                }
                EntryCleanup::NextEndStepReturnToOwnerHand => {
                    for recipient in recipients {
                        self.register_delayed_return_to_owner_hand(&packet.item, recipient);
                    }
                }
                EntryCleanup::WatchDeath { ability } => {
                    self.watch_entered_creatures_dying(&packet.item, ability, recipients)
                }
                EntryCleanup::NextStep {
                    step,
                    relation,
                    ability,
                } => self.schedule_delayed_step(
                    &packet.item,
                    step,
                    relation,
                    ability,
                    recipients,
                    None,
                ),
                EntryCleanup::Token {
                    cleanup,
                    death_trigger,
                } => {
                    let recipients: Vec<_> = recipients.collect();
                    if let Some(ability) = death_trigger
                        && !recipients.is_empty()
                    {
                        assert_eq!(
                            packet.item.trigger_definition().triggers()[usize::from(ability)]
                                .condition
                                .event(),
                            TriggerCondition::SelfDies,
                        );
                        // Only actual entrants gain this layer-six ability.
                        // All of them receive it before state-based actions.
                        let timestamp = self.next_role_timestamp();
                        for &recipient in &recipients {
                            self.grant_permanent_triggers(
                                &packet.item,
                                recipient,
                                &[ability],
                                timestamp,
                            );
                        }
                    }
                    self.register_delayed_token_cleanup(&packet.item, recipients, cleanup);
                }
            }
        }
        let shuffle_libraries = match &batch.completion {
            Some(EntryCompletion::ShuffleLibraries(players)) => *players,
            _ => [false; 2],
        };
        let revealed_library = match batch.completion {
            Some(EntryCompletion::LinkedExileReturns(rows)) => {
                self.queue_linked_exile_return_triggers((*rows).into(), &events);
                None
            }
            Some(EntryCompletion::RememberRevealedLibrarySingleton(revealed)) => Some(revealed),
            Some(EntryCompletion::RestoreKnownHandUnlessFaceDownEntry(prior)) => {
                if !events
                    .iter()
                    .any(|e| e.moved && e.destination == Zone::Battlefield)
                {
                    let known = linear::IdSet::objects(&prior);
                    let objects = &self.state.objects;
                    self.state.known_hand =
                        prior
                            .iter()
                            .copied()
                            .chain(
                                self.state.known_hand.iter().copied().filter(|&object| {
                                    !known.contains(linear::identity(Some(object)))
                                }),
                            )
                            .filter(|object| {
                                objects.get(object.card as usize).is_some_and(|row| {
                                    row.zone == Zone::Hand && row.generation == object.generation
                                })
                            })
                            .collect();
                }
                None
            }
            _ => None,
        };
        for (equipment, recipient) in equipment_on_entry {
            self.attach_equipment_with_event(equipment, recipient, false);
        }
        if !blocking_entries.is_empty() {
            self.enter_blocking(&blocking_entries);
        }
        if let Some(context) = batch.discard_context {
            self.finish_discard_events(&events, context);
        } else {
            self.finish_zone_events(&events, &[]);
        }
        for (player, land, zone, owner, links) in played_lands {
            self.linked_card_play_triggers(player, land, &links);
            self.land_play_triggers(player, land, zone, owner);
        }
        // "Loses all abilities" follows the return event; it does not describe
        // the entrant as having no abilities (CR 611.2e). Its entry abilities
        // and replacements apply before this permanent, exact-object effect.
        for (recipient, source) in return_ability_results {
            if self.object_ref(recipient.card) == recipient && self.on_battlefield(recipient.card) {
                self.apply_return_modification(recipient, ReturnKind::WithoutAbilities, source);
            }
        }
        // The entry event and its frozen trigger facts precede this subsequent
        // attachment. Packets cannot be stacked until the surrounding resolution ends.
        for (recipient, source, keywords, permanent) in keyword_results {
            if self.object_ref(recipient.card) == recipient && self.on_battlefield(recipient.card) {
                if permanent {
                    self.grant_keyword_effects_for_incarnation(&[recipient.card], source, keywords);
                } else {
                    self.grant_keyword_effects(&[recipient.card], source, keywords);
                }
            }
        }
        for (recipient, grant) in attack_trigger_results {
            self.grant_returned_attack_trigger(recipient, &grant);
        }
        for (recipient, source) in ability_results {
            self.blank_and_grant_haste(recipient, source);
        }
        for (equipment, recipient) in equipment_results {
            self.attach_equipment(equipment, recipient);
        }
        self.refresh_controllers();
        if let Some((player, original, previous_toughness)) = returned_toughness {
            let target = events
                .iter()
                .find(|event| event.before.reference == original);
            // CR 400.7j and 608.2h: follow the move to a public zone, or use
            // graveyard LKI if an entry replacement put the card somewhere hidden.
            let reference = target.map_or(original, |event| event.after);
            let zone = self.state.objects[reference.card as usize].zone;
            let visible = matches!(
                zone,
                Zone::Battlefield | Zone::Graveyard | Zone::Command | Zone::Stack
            ) || zone == Zone::Exile && !self.exiled_face_down(reference);
            let toughness = if self.object_ref(reference.card) == reference && visible {
                self.stats(reference.card).toughness
            } else {
                previous_toughness
            };
            self.gain_life(player, toughness);
        }
        for (reference, controller, subtype, amount) in life_results {
            if self.object_ref(reference.card) == reference
                && self.on_battlefield(reference.card)
                && self.has_subtype(reference.card, subtype)
            {
                self.gain_life(controller, i128::from(amount));
            }
        }
        // The entry event precedes the subsequent suspect instruction.
        for recipient in suspect_results {
            self.set_suspected(recipient, true);
        }
        role_results.retain(|&(controller, token, recipient)| {
            self.aura_can_enchant(token, controller, recipient)
        });
        match role_results.as_slice() {
            [] => (),
            &[(controller, token, recipient)] => {
                self.stage_token_creation(
                    controller,
                    token,
                    1,
                    false,
                    replacements::TokenCompletion::RoleAttach(recipient),
                );
            }
            _ => {
                // A single returned meld can yield multiple creatures. Create
                // the Roles for all eligible fronts in the same token event.
                let mut batches: Vec<(Player, Card, Vec<ObjectRef>)> = Vec::new();
                for (controller, token, recipient) in role_results {
                    if let Some((_, _, recipients)) = batches
                        .iter_mut()
                        .find(|batch| batch.0 == controller && batch.1 == token)
                    {
                        recipients.push(recipient);
                    } else {
                        batches.push((controller, token, vec![recipient]));
                    }
                }
                for (controller, token, recipients) in batches {
                    self.stage_role_creation(controller, token, recipients);
                }
            }
        }
        self.shuffle_participating_libraries(shuffle_libraries);
        if let Some(player) = batch.shuffle_after {
            self.shuffle_library_cards(player);
            if let Some(revealed) = revealed_library {
                self.remember_revealed_library_singleton(player, &revealed);
            }
        }
        // A separate counter event starts only after all entry observers retained
        // their pre-counter facts. The exact successful results survive choices.
        if !post_counter_results.is_empty() {
            let placements = post_counter_results
                .into_iter()
                .filter_map(|(object, amount, placed_by)| {
                    if !self.on_battlefield(object.card) || self.object_ref(object.card) != object {
                        return None;
                    }
                    let o = &self.state.objects[object.card as usize];
                    Some(replacements::CounterPlacement {
                        object,
                        amount,
                        placed_by,
                        card: o.card,
                        owner: o.owner,
                        controller: o.controller,
                        protector: self.battle_protector(object),
                        subtypes: self.granted_subtypes(object.card),
                        kind: self.current_kinds(object.card),
                        power: self.stats(object.card).power,
                        effect: true,
                        entry_index: None,
                        phyrexian_life: 0,
                        private: false,
                    })
                })
                .collect();
            self.stage_counter_placements(placements, replacements::ResumeMode::Program);
        }
    }
    /// Settle transactions at the action boundary until a player choice blocks.
    pub(super) fn advance_entries(&mut self) -> bool {
        self.advance_entries_with_resume(true)
    }

    /// A synchronous handoff retains its caller's ownership of the program.
    pub(super) fn advance_entries_with_resume(&mut self, resume_program: bool) -> bool {
        loop {
            if self.state.outcome.is_some() {
                self.state.entry_batch = None;
                return false;
            }
            let Some(batch) = self.state.entry_batch.as_mut() else {
                return false;
            };
            if batch.resume.is_none() {
                batch.resume = Some(self.state.pending.clone());
            }
            if batch.copying {
                if self.entry_processing_pending() {
                    return true;
                }
                let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
                batch.offer = None;
                if self.advance_entry_copies() {
                    return true;
                }
                if self.advance_entry_replacement_entrant() {
                    return true;
                }
                let pending_devour = self
                    .state
                    .entry_batch
                    .as_ref()
                    .or_rollback("entry batch")
                    .moves
                    .iter()
                    .any(entry_devour::needs_devour);
                if !pending_devour {
                    if self.advance_observable_entry_order(None) {
                        return true;
                    }
                    self.replace_uncast_creature_entries();
                }
                if self.advance_entry_exiles() {
                    return true;
                }
                match self.advance_entry_devour() {
                    entry_devour::Advance::Choosing => return true,
                    entry_devour::Advance::NestedEntry => continue,
                    entry_devour::Advance::Ready => (),
                }
                // A selected as-entry sacrifice may have removed the source
                // before this previously deferred replacement is considered.
                if pending_devour {
                    if self.advance_entry_replacement_entrant()
                        || self.advance_observable_entry_order(None)
                    {
                        return true;
                    }
                    self.replace_uncast_creature_entries();
                }
                if self.advance_entry_processing() {
                    return true;
                }
                let mut batch = *self.state.entry_batch.take().or_rollback("entry batch");
                // Devour can immediately return a card that was also scheduled
                // to enter in this batch. The older move no longer has its object.
                batch.moves.retain(|movement| {
                    self.object_ref(movement.before.id) == movement.before.reference
                });
                self.initialize_entry_batch(batch);
                continue;
            }
            if self.advance_entry_tap_effects() {
                return true;
            }
            while let Some((index, owner)) = self.state.entry_batch.as_ref().and_then(|batch| {
                batch
                    .choices
                    .get(batch.next)
                    .map(|&index| (index, batch.moves[index].controller))
            }) {
                let movement = &self
                    .state
                    .entry_batch
                    .as_ref()
                    .or_rollback("entry batch")
                    .moves[index];
                if movement.choose_attacking_defender {
                    let attacking = self.attacking_return_combat(owner)
                        && (movement.attacking_entry_creature || movement.entry_kinds() & 1 != 0);
                    if attacking
                        && self.visit_entry_attacking_defenders(owner, &mut |defender| {
                            defender != CombatDefender::Player(owner.other())
                        })
                    {
                        self.state.pending = Pending::EntryAttackingDefender { player: owner };
                        return true;
                    }
                    let movement = &mut self
                        .state
                        .entry_batch
                        .as_mut()
                        .or_rollback("entry batch")
                        .moves[index];
                    movement.choose_attacking_defender = false;
                    movement.attacking = attacking.then_some(CombatDefender::Player(owner.other()));
                    continue;
                }
                if let Some(kind) = movement.intrinsic_entry_choice()
                    && movement.choice.is_none()
                    && movement.early_entry_choice
                        != Some(entry_tap::EarlyEntryChoice::ValueFinished)
                    && match kind {
                        EntryChoiceKind::OtherControlledCreature => {
                            entry_choices::other_controlled_creatures(
                                self,
                                movement.before.reference,
                                movement.controller,
                            )
                            .next()
                            .is_some()
                        }
                        EntryChoiceKind::CopyCreatureForAttachment => {
                            self.attachment_copy_donors().next().is_some()
                        }
                        EntryChoiceKind::OptionalNonlandPermanent => {
                            entry_choices::nonland_permanents(self, movement.before.reference)
                                .next()
                                .is_some()
                        }
                        _ => true,
                    }
                {
                    if self.offer_entry_value(index) {
                        return true;
                    }
                    continue;
                }
                if movement.life_paid.is_none()
                    && matches!(movement.intrinsic_entry_tapped(), EntryTapped::PayLife(_))
                {
                    if self.can_pay_entry_life() {
                        self.state.pending = Pending::EntryLife { player: owner };
                        return true;
                    }
                    // An optional positive payment is impossible below the cost.
                    self.choose_entry_life(false);
                    continue;
                }
                if !movement.needs_aura_attachment() {
                    self.state
                        .entry_batch
                        .as_mut()
                        .or_rollback("entry batch")
                        .next += 1;
                    continue;
                }
                let eligible =
                    if movement.returned_aura.is_none() && movement.before.card.enchants_player() {
                        [Player::P0, Player::P1]
                            .into_iter()
                            .any(|player| self.entry_player_candidate(player))
                    } else {
                        self.aura_entry_candidates(None).next().is_some()
                    };
                if eligible {
                    self.state.pending = Pending::AuraEntry { player: owner };
                    return true;
                }
                // No object moves for an impossible entry, except an Aura on the
                // stack goes to its owner's graveyard (CR303.4g).
                let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
                batch.moves[index].reject_aura_entry();
                batch.next += 1;
            }
            if self.advance_entry_keyword_choices() {
                return true;
            }
            if !self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .entry_bonuses_ready
            {
                let mut batch = self.state.entry_batch.take().or_rollback("entry batch");
                self.add_entry_counter_bonuses(&mut batch.moves, batch.frozen.is_some());
                batch.entry_bonuses_ready = true;
                Self::rebuild_entry_counter_order(&mut batch, self.state.active);
                self.state.entry_batch = Some(batch);
            }
            while self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .counter_next
                < self
                    .state
                    .entry_batch
                    .as_ref()
                    .or_rollback("entry batch")
                    .counter_order
                    .len()
            {
                let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
                let index = batch.counter_order[batch.counter_next];
                batch.counter_next += 1;
                let m = batch.moves[index].clone();
                if m.destination != Zone::Battlefield || m.skipped || m.counters.is_empty() {
                    continue;
                }
                let type_sensitive = m.requires_characteristic_preview(self)
                    || replacements::entry_kind_sensitive(self)
                    || (m.counters.minus_one > 0
                        && replacements::minus_counter_entry_kind_sensitive(self, m.controller));
                let preview = if type_sensitive
                    || replacements::entry_power_sensitive(self, m.controller, m.before.card)
                {
                    self.ghost_entry_preview(&m.replacement_preview())
                } else {
                    None
                };
                let mut p = replacements::CounterPlacement {
                    placed_by: m.controller,
                    object: m.before.reference,
                    card: m.before.card,
                    owner: m.before.owner,
                    controller: m.controller,
                    protector: m.battle_protector,
                    subtypes: if type_sensitive {
                        preview.as_ref().map_or_else(
                            || Self::entry_replacement_subtypes(&m),
                            |view| view.granted_subtypes,
                        )
                    } else {
                        Self::entry_replacement_subtypes(&m)
                    },
                    kind: if type_sensitive {
                        preview
                            .as_ref()
                            .map_or_else(|| m.entry_kinds(), |view| view.kinds)
                    } else {
                        m.entry_kinds()
                    },
                    power: preview.as_ref().map_or(m.before.power, |view| view.power),
                    amount: m.counters.clone(),
                    effect: true,
                    entry_index: Some(index),
                    phyrexian_life: m.intrinsic_entry_phyrexian_life(),
                    private: !visible(&m, m.before.owner.other(), &self.state.known_hand),
                };
                if let Some(frozen) = self
                    .state
                    .entry_batch
                    .as_ref()
                    .and_then(|b| b.frozen.as_ref())
                {
                    frozen
                        .entries
                        .apply_types(p.controller, &mut p.kind, &mut p.subtypes);
                }
                self.stage_counter_placements(vec![p], replacements::ResumeMode::Entry);
                if self.advance_replacements(false) {
                    return true;
                }
            }
            if self.advance_entry_timestamps() {
                return true;
            }
            let mut batch = *self.state.entry_batch.take().or_rollback("entry batch");
            if let Some(checkpoint) = batch.atomic_cost.take() {
                let invalid = checkpoint.components.iter().any(|&(reference, zone)| {
                    self.state
                        .objects
                        .get(reference.card as usize)
                        .is_none_or(|object| {
                            object.generation != reference.generation || object.zone != zone
                        })
                });
                if invalid {
                    let mut before = *checkpoint.before;
                    zone_replacements::transfer_live_replay(
                        &mut self.state.zone_rules,
                        &mut before.zone_rules,
                    );
                    self.state = before;
                    if let Some(pc) = checkpoint.failure_pc {
                        self.state
                            .resolving
                            .as_mut()
                            .or_rollback("atomic cost failure continuation")
                            .pc = pc;
                    }
                    if resume_program && self.state.resolving.is_some() {
                        self.run_program();
                    }
                    return false;
                }
            }
            self.state.pending = batch.resume.clone().or_rollback("clone");
            let replacement_resume = batch.replacement_resume.take();
            let resume_entry = batch.resume_entry.take();
            let completes_manifest = self.state.manifest.as_ref().is_some_and(|state| {
                batch.moves.iter().any(|movement| {
                    movement.face_down.is_some()
                        && state
                            .choices
                            .iter()
                            .any(|choice| choice.selected == Some(movement.before.reference))
                })
            });
            self.commit_entries(batch);
            if let Some(transform) = &mut self.state.transform_choices {
                transform.resume = faces::TransformResume::Entry {
                    completes_manifest,
                    enclosing_entry: resume_entry,
                    enclosing_replacement: replacement_resume,
                };
                return self.advance_transform_choices();
            }
            if self.resume_after_entry(
                completes_manifest,
                resume_entry,
                replacement_resume,
                resume_program,
            ) {
                return true;
            }
        }
    }

    pub(super) fn resume_after_entry(
        &mut self,
        completes_manifest: bool,
        enclosing_entry: Option<Box<EntryBatch>>,
        enclosing_replacement: Option<Box<replacements::ReplacementState>>,
        resume_program: bool,
    ) -> bool {
        if completes_manifest {
            self.finish_manifest_entry();
        }
        if let Some(outer) = enclosing_entry {
            self.resume_entry_after_nested(outer);
            return false;
        }
        if let Some(outer) = enclosing_replacement {
            self.state.replacements = Some(outer);
            if self.advance_replacements(resume_program) {
                return true;
            }
        } else if resume_program && self.state.resolving.is_some() {
            self.run_program();
        }
        if self.state.announcing.as_ref().is_some_and(|a| {
            a.additional_paid
                || a.cast_costs
                    .as_ref()
                    .is_some_and(|c| c.mana_closed && c.active.is_none())
        }) {
            self.finish_announcement();
        }
        false
    }
    // A raw proposal selects one incarnation, even if its card slot was reused.
    pub(super) fn entry_candidate_ids(&self, only: Option<ObjectRef>) -> std::ops::Range<usize> {
        match only {
            None => 0..self.state.objects.len(),
            Some(r) => {
                let id = r.card as usize;
                if self
                    .state
                    .objects
                    .get(id)
                    .is_some_and(|o| o.generation == r.generation)
                {
                    id..id + 1
                } else {
                    0..0
                }
            }
        }
    }
    // One immutable traversal represents one prospective entrant. Its
    // characteristics are independent of the host being considered. Do not
    // project the battlefield until a potential recipient makes it necessary.
    pub(super) fn aura_host_test<'a>(
        &'a self,
        movement: &'a EntryMove,
    ) -> impl Fn(&ObjectRef) -> bool + 'a {
        let preview = std::cell::LazyCell::new(move || {
            self.ghost_entry_preview(&movement.replacement_preview())
        });
        move |&target| {
            legality_work::charge(1);
            movement.can_enter_attached_to(self, target, || preview.as_ref())
        }
    }
    pub(super) fn aura_hosts<'a>(
        &'a self,
        movement: &'a EntryMove,
        only: Option<ObjectRef>,
    ) -> impl Iterator<Item = ObjectRef> + 'a {
        self.entry_candidate_ids(only)
            .map(|id| self.object_ref(id as CardId))
            .filter(self.aura_host_test(movement))
    }
    pub(super) fn aura_entry_candidates(
        &self,
        only: Option<ObjectRef>,
    ) -> impl Iterator<Item = ObjectRef> + '_ {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let movement = &batch.moves[batch.choices[batch.next]];
        let mut entering = linear::IdSet::default();
        legality_work::relation_reads(batch.moves.len());
        for m in &batch.moves {
            entering.insert(m.before.id);
        }
        self.aura_hosts(movement, only)
            .filter(move |target| !entering.contains(target.card))
    }

    pub(super) fn can_offer_aura_for_controlled_creature(
        &self,
        id: CardId,
        controller: Player,
    ) -> bool {
        let card = self.state.objects[id as usize].card;
        if card.aura().is_none()
            || ability_world::CharacteristicWorld::direct_entry_prohibited(self, id)
        {
            return false;
        }
        let mut movement = self.entry_move(id, Zone::Battlefield, false);
        movement.controller = controller;
        movement.attach_to_controlled_creature = true;
        self.aura_hosts(&movement, None).next().is_some()
    }
    /// An optional zone move needs a feasible battlefield entry. Aura
    /// attachment uses the prospective controller and current possible hosts.
    pub(super) fn can_offer_permanent_entry(&self, id: CardId, controller: Player) -> bool {
        if self.current_kinds(id) & crate::cards::PERMANENT_KINDS == 0
            || ability_world::CharacteristicWorld::direct_entry_prohibited(self, id)
        {
            return false;
        }
        let object = &self.state.objects[id as usize];
        let card = if object.zone == Zone::Stack {
            self.effective_spell_card(id)
        } else {
            object.card
        };
        if card.enchants_player() {
            return [Player::P0, Player::P1].into_iter().any(|player| {
                ability_world::player_aura_can_enchant(
                    self,
                    card,
                    self.object_name(id),
                    controller,
                    player,
                )
            });
        }
        if card.aura().is_none() {
            return true;
        }
        let mut movement = self.entry_move(id, Zone::Battlefield, false);
        movement.controller = controller;
        self.aura_hosts(&movement, None).next().is_some()
    }
    pub(super) fn entry_player_candidate(&self, player: Player) -> bool {
        let Some(batch) = self.state.entry_batch.as_ref() else {
            return false;
        };
        let movement = &batch.moves[batch.choices[batch.next]];
        movement.returned_aura.is_none()
            && ability_world::player_aura_can_enchant(
                self,
                movement.before.card,
                movement.before.name,
                movement.controller,
                player,
            )
    }
    pub(super) fn visit_entry_attacking_defenders(
        &self,
        player: Player,
        emit: &mut impl FnMut(CombatDefender) -> bool,
    ) -> bool {
        let Some(batch) = self.state.entry_batch.as_ref() else {
            return false;
        };
        let restricted =
            batch.moves[batch.choices[batch.next]].attacking_only_opponent_or_planeswalker;
        self.visit_attacking_defenders(player, &mut |defender| {
            if restricted && matches!(defender, CombatDefender::Battle(_)) {
                return false;
            }
            let moving = match defender {
                CombatDefender::Player(_) => false,
                CombatDefender::Battle(object) | CombatDefender::Planeswalker(object) => batch
                    .moves
                    .iter()
                    .any(|movement| movement.before.reference == object && !movement.skipped),
            };
            !moving && emit(defender)
        })
    }
    pub(super) fn choose_entry_attacking_defender(&mut self, defender: CombatDefender) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let movement = &mut batch.moves[batch.choices[batch.next]];
        movement.choose_attacking_defender = false;
        movement.attacking = Some(defender);
    }
    pub(super) fn choose_aura_attachment(&mut self, target: ObjectRef) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let index = batch.choices[batch.next];
        batch.moves[index].attachment = Some(target);
        batch.next += 1;
    }
    pub(super) fn choose_aura_player_attachment(&mut self, player: Player) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        batch.moves[batch.choices[batch.next]].player_attachment = Some(player);
        batch.next += 1;
    }
    pub(super) fn early_entry_value_index(&self) -> Option<usize> {
        let batch = self.state.entry_batch.as_ref()?;
        batch.copying.then_some(())?;
        batch.moves.iter().position(|movement| {
            movement.early_entry_choice == Some(entry_tap::EarlyEntryChoice::Selected)
                && matches!(
                    entry_tap::ObservableEntryEffect::for_move(movement),
                    Some(entry_tap::ObservableEntryEffect::Value(_))
                )
        })
    }

    pub(super) fn current_entry_value_index(&self) -> Option<usize> {
        if let Some(index) = self.early_entry_value_index() {
            return Some(index);
        }
        let batch = self.state.entry_batch.as_ref()?;
        if let Some(event) = batch.tap_events.get(batch.tap_next) {
            let movement = &batch.moves[event.index];
            if movement.choice.is_none()
                && movement.intrinsic_entry_choice() == Some(EntryChoiceKind::BasicLandType)
            {
                return Some(event.index);
            }
        }
        batch.choices.get(batch.next).copied()
    }
    pub(super) fn can_pay_entry_life(&self) -> bool {
        if let Some((movement, cost)) = self.entry_tap_payment() {
            return self.state.players[movement.controller.index()].life >= i128::from(cost);
        }
        let Some(batch) = self.state.entry_batch.as_ref() else {
            return false;
        };
        let movement = &batch.moves[batch.choices[batch.next]];
        let EntryTapped::PayLife(cost) = movement.before.card.entry_tapped() else {
            unreachable!()
        };
        self.state.players[movement.controller.index()].life >= i128::from(cost)
    }
    pub(super) fn choose_entry_life(&mut self, pay: bool) {
        assert!(!pay || self.can_pay_entry_life());
        if self.finish_entry_tap_payment(pay) {
            return;
        }
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let movement = &mut batch.moves[batch.choices[batch.next]];
        let EntryTapped::PayLife(cost) = movement.before.card.entry_tapped() else {
            unreachable!()
        };
        let player = movement.controller;
        movement.life_paid = Some(pay);
        movement.tapped |= !pay;
        batch.next += 1;
        if pay {
            self.pay_life(player, i128::from(cost));
        }
    }
    pub(super) fn entry_life_view(&self, viewer: Player) -> Option<EntryLifeView> {
        if !matches!(self.state.pending, Pending::EntryLife { .. }) {
            return None;
        }
        let batch = self.state.entry_batch.as_ref()?;
        let movement = if let Some((movement, _)) = self.entry_tap_payment() {
            movement
        } else {
            batch.moves.get(*batch.choices.get(batch.next)?)?
        };
        let visible = batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        if !visible(movement) {
            return None;
        }
        let EntryTapped::PayLife(cost) = movement.before.card.entry_tapped() else {
            return None;
        };
        Some(EntryLifeView {
            object: movement.before.reference,
            card: movement.before.card,
            cost,
            already_tapped: movement.tapped,
            selected: batch.selected_life(&visible),
            selected_attachments: batch.selected_attachments(&visible),
            selected_player_attachments: batch.selected_player_attachments(&visible),
        })
    }
    pub(super) fn aura_entry_view(&self, viewer: Player) -> Option<AuraEntryView> {
        if !matches!(self.state.pending, Pending::AuraEntry { .. }) {
            return None;
        }
        let batch = self.state.entry_batch.as_ref()?;
        let movement = if let Some((movement, _)) = self.entry_tap_payment() {
            movement
        } else {
            batch.moves.get(*batch.choices.get(batch.next)?)?
        };
        let visible = batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        if !visible(movement) {
            return None;
        }
        Some(AuraEntryView {
            aura: movement.before.reference,
            card: movement.before.card,
            candidates: self.choice_hint(|| self.aura_entry_candidates(None).collect()),
            player_candidates: self.choice_hint(|| {
                [Player::P0, Player::P1]
                    .into_iter()
                    .filter(|&player| self.entry_player_candidate(player))
                    .collect()
            }),
            selected: batch.selected_attachments(&visible),
            selected_player_attachments: batch.selected_player_attachments(&visible),
            selected_life: batch.selected_life(&visible),
        })
    }
}

/// Public objects about to receive simultaneous timestamps, oldest first.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryTimestampObjectView {
    pub object: ObjectRef,
    pub card: Card,
    pub controller: Player,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EntryTimestampView {
    pub controller: Player,
    pub candidates: Vec<EntryTimestampObjectView>,
    pub selected: Vec<EntryTimestampObjectView>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn entry_has_timestamp(m: &EntryMove) -> bool {
        m.destination == Zone::Battlefield
            && m.before.zone != Zone::Battlefield
            && (!m.before.is_token()
                || m.before.copy_recipe.is_some()
                || CounterAmounts::from(&m.counters)
                    .keyword_amounts()
                    .iter()
                    .any(|n| *n > 0))
            && !m.before.card.is_emblem()
            && !m.skipped
            && (m
                .copy_preparation
                .as_ref()
                .is_some_and(|copy| copy.recipe.is_some())
                || m.attachment_copy.is_some()
                || m.artifact_return
                || m.enchantment_return
                || m.animation.is_some()
                || m.ghost_vacuum_after.is_some()
                || m.food_return.is_some()
                || m.return_modification
                    .is_some_and(|(kind, _)| kind != ReturnKind::WithoutAbilities)
                || m.before.card.base_stat_setter().is_some()
                || !m.before.card.live_static_effects().is_empty()
                || m.before.card.role().is_some()
                || m.before.card.has_layer6_provider()
                || CounterAmounts::from(&m.counters)
                    .keyword_amounts()
                    .iter()
                    .any(|n| *n > 0))
    }
    fn entry_timestamp_indices(&self, batch: &EntryBatch) -> Vec<usize> {
        let hand_has_limit = batch
            .moves
            .iter()
            .any(|m| Self::hand_entry(m) && m.before.card.has_finite_hand_size_setting());
        let mut ids = Vec::new();
        for controller in [self.state.active, self.state.active.other()] {
            ids.extend(batch.moves.iter().enumerate().filter_map(|(i, m)| {
                (m.controller == controller
                    && (Self::entry_has_timestamp(m) || hand_has_limit && Self::hand_entry(m)))
                .then_some(i)
            }));
        }
        ids
    }
    fn entry_needs_timestamp_choice(&self, batch: &EntryBatch) -> bool {
        let indices = self.entry_timestamp_indices(batch);
        [Player::P0, Player::P1].iter().any(|&p| {
            indices
                .iter()
                .filter(|&&i| batch.moves[i].controller == p)
                .count()
                > 1
        })
    }
    fn remaining_timestamp_indices(&self) -> Vec<usize> {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let mut chosen = legality_work::table(false, batch.moves.len());
        for &i in &batch.timestamp_order {
            chosen[i] = true;
        }
        let ids: Vec<_> = self
            .entry_timestamp_indices(batch)
            .into_iter()
            .filter(|&i| !chosen[i])
            .collect();
        let Some(&first) = ids.first() else {
            return ids;
        };
        let controller = batch.moves[first].controller;
        ids.into_iter()
            .filter(|&i| batch.moves[i].controller == controller)
            .collect()
    }
    fn advance_entry_timestamps(&mut self) -> bool {
        loop {
            let ids = self.remaining_timestamp_indices();
            if ids.is_empty() {
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .timestamps_ready = true;
                return false;
            }
            if ids.len() == 1 {
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .timestamp_order
                    .push(ids[0]);
                continue;
            }
            let player = self
                .state
                .entry_batch
                .as_ref()
                .or_rollback("entry batch")
                .moves[ids[0]]
                .controller;
            self.state.pending = Pending::EntryTimestamp { player };
            return true;
        }
    }
    pub(super) fn entry_timestamp_candidates(&self) -> Vec<ObjectRef> {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        self.remaining_timestamp_indices()
            .into_iter()
            .map(|i| batch.moves[i].before.reference)
            .collect()
    }
    pub(super) fn choose_entry_timestamp(&mut self, object: ObjectRef) {
        let i = self
            .remaining_timestamp_indices()
            .into_iter()
            .find(|&i| {
                self.state
                    .entry_batch
                    .as_ref()
                    .or_rollback("entry batch")
                    .moves[i]
                    .before
                    .reference
                    == object
            })
            .or_rollback("validated timestamp choice");
        self.state
            .entry_batch
            .as_mut()
            .or_rollback("entry batch")
            .timestamp_order
            .push(i);
    }
    pub(super) fn entry_timestamp_view(&self, viewer: Player) -> Option<EntryTimestampView> {
        let Pending::EntryTimestamp { player } = self.state.pending else {
            return None;
        };
        let batch = self.state.entry_batch.as_ref()?;
        let view = |i: usize| {
            let m = &batch.moves[i];
            EntryTimestampObjectView {
                object: m.before.reference,
                card: m.before.card,
                controller: m.controller,
            }
        };
        // Entry remains a single transaction. Ordering continuous sources must
        // not publish cards that are still selected in a private library/hand.
        let visible = batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        let visible_index = |&i: &usize| visible(&batch.moves[i]);
        let candidates: Vec<_> = self
            .remaining_timestamp_indices()
            .into_iter()
            .filter(visible_index)
            .map(view)
            .collect();
        let selected: Vec<_> = batch
            .timestamp_order
            .iter()
            .copied()
            .filter(visible_index)
            .map(view)
            .collect();
        if candidates.is_empty() && selected.is_empty() {
            return None;
        }
        Some(EntryTimestampView {
            controller: player,
            candidates,
            selected,
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn has_entry_counter_provider(&self) -> bool {
        self.state.static_sources.iter().any(|&id| {
            self.state.objects[id as usize].zone == Zone::Battlefield
                && self.state.objects[id as usize]
                    .card
                    .static_fragments().any(|f| {
                            matches!(
                                f,
                                crate::cards::StaticAbilityFragment::OtherSubtypeEntryCounters(_)
                                    | crate::cards::StaticAbilityFragment::ControlledSubtypeEntryCounters { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureSubtypeEntryCounters { .. } | crate::cards::StaticAbilityFragment::OtherSubtypeEntryCountersAfterOpponentLifeLoss { .. }
                                    | crate::cards::StaticAbilityFragment::OtherControlledEntryCountersByManaValue { .. }
                                    | crate::cards::StaticAbilityFragment::ControlledCreatureEntryCountersForLandsEntered
                                    | crate::cards::StaticAbilityFragment::OtherControlledCreatureEntryCountersByStat { .. }
                                    | crate::cards::StaticAbilityFragment::OtherControlledCreatureEntryCountersForTreasureMana
                                    | crate::cards::StaticAbilityFragment::ControlledAdventureCreatureEntryCounter
                                    | crate::cards::StaticAbilityFragment::OtherControlledNonHumanEntryCounter
                                    | crate::cards::StaticAbilityFragment::OtherControlledChosenCreatureEntryCounter
                                    | crate::cards::StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(_)
                                    | crate::cards::StaticAbilityFragment::ControlledPlaneswalkerEntryLoyalty
                            )
                        })
        })
    }
    fn rebuild_entry_counter_order(batch: &mut EntryBatch, active: Player) {
        batch.counter_order = batch
            .moves
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                m.destination == Zone::Battlefield && !m.skipped && m.counters.has_any()
            })
            .map(|(index, _)| index)
            .collect();
        linear::order(&mut batch.counter_order, |&i| {
            u128::from(batch.moves[i].controller != active)
        });
    }
    fn add_entry_counter_bonuses(&self, moves: &mut [EntryMove], frozen: bool) {
        apply_player_entry_counter_grants(self, moves, |m| self.ghost_entry_preview(m));
        // A token replacing a death already used the complete pre-event set.
        if frozen {
            return;
        }
        let mut chosen_counters = [
            std::collections::BTreeMap::new(),
            std::collections::BTreeMap::new(),
        ];
        let mut chosen_providers = std::collections::BTreeMap::new();
        let mut loyalty = [0u64; 2];
        let query = std::cell::LazyCell::new(|| self.characteristic_query());
        // Only a live provider unlocks the battlefield count. Ordinary entry
        // batches never acquire an all-object scan from this mechanic.
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            if source.zone != Zone::Battlefield {
                continue;
            }
            for fragment in source.card.static_fragments() {
                if matches!(
                    fragment,
                    StaticAbilityFragment::ControlledAdventureCreatureEntryCounter
                        | StaticAbilityFragment::OtherControlledNonHumanEntryCounter
                ) && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    add_filtered_creature_entry_counter(
                        moves,
                        self.object_ref(id),
                        source.controller,
                        fragment,
                        |m| self.ghost_entry_preview(m),
                    );
                }
                if matches!(
                    fragment,
                    StaticAbilityFragment::OtherControlledChosenCreatureEntryCounter
                ) && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                    && let Some(EntryChoiceValue::CreatureType(chosen)) =
                        ability_world::CharacteristicWorld::entry_value(self, self.object_ref(id))
                {
                    let name = chosen.name();
                    let count = chosen_counters[source.controller.index()]
                        .entry(name)
                        .or_insert(0u64);
                    *count = count
                        .checked_add(1)
                        .capacity("entry counter providers exhausted");
                    chosen_providers.insert(self.object_ref(id), (source.controller, name));
                }
                if matches!(
                    fragment,
                    StaticAbilityFragment::ControlledPlaneswalkerEntryLoyalty
                ) && query.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    let count = &mut loyalty[source.controller.index()];
                    *count = count
                        .checked_add(1)
                        .capacity("entry counter providers exhausted");
                }
                if let StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(kind) =
                    *fragment
                    && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    add_legendary_creature_entry_counter(moves, source.controller, kind, |m| {
                        self.ghost_entry_preview(m)
                    });
                }
                if let crate::cards::StaticAbilityFragment::OtherControlledEntryCountersByManaValue {
                        filter, kind, maximum, at_most, above,
                    } = *fragment
                        && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                    {
                        for movement in moves.iter_mut() {
                            if movement.destination == Zone::Battlefield
                                && !movement.skipped
                                && movement.controller == source.controller
                                && movement.before.reference != self.object_ref(id)
                                && let Some(amount) = self.entry_counter_bonus_by_mana_value(movement, filter, maximum, at_most, above)
                            {
                                movement.counters.add(kind, amount);
                            }
                        }
                    }
                if matches!(
                    fragment,
                    StaticAbilityFragment::OtherControlledCreatureEntryCountersForTreasureMana
                ) && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    add_treasure_mana_entry_counters(
                        moves,
                        self.object_ref(id),
                        source.controller,
                        |movement| self.ghost_entry_preview(movement),
                    );
                }
                if let StaticAbilityFragment::OtherControlledCreatureEntryCountersByStat {
                    kind,
                    amount,
                } = *fragment
                    && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    let reference = self.object_ref(id);
                    let count = self.stat_value(amount, reference, source.controller);
                    if count > 0 {
                        let count = u64::try_from(count).capacity("entry counter bonus exhausted");
                        for movement in moves.iter_mut() {
                            if movement.before.reference != reference
                                && self
                                    .ghost_entry_preview(&movement.replacement_preview())
                                    .is_some_and(|view| {
                                        view.controller == source.controller && view.is_creature()
                                    })
                            {
                                movement.counters.add(kind, count);
                            }
                        }
                    }
                }
                if matches!(
                    fragment,
                    StaticAbilityFragment::ControlledCreatureEntryCountersForLandsEntered
                ) {
                    let count =
                        self.state.players[source.controller.index()].lands_entered_this_turn;
                    if count > 0
                        && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                    {
                        for movement in moves.iter_mut() {
                            if self
                                .ghost_entry_preview(&movement.replacement_preview())
                                .is_some_and(|view| {
                                    view.controller == source.controller && view.is_creature()
                                })
                            {
                                movement.counters.add(CounterKind::PlusOne, count);
                            }
                        }
                    }
                }
                if let crate::cards::StaticAbilityFragment::ControlledCreatureSubtypeEntryCounters {
                    subtypes,
                    kind,
                    amount,
                } = *fragment
                    && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    for movement in moves.iter_mut() {
                        if !movement.skipped
                            && movement.destination == Zone::Battlefield
                            && movement.controller == source.controller
                            && self
                                .ghost_entry_preview(&movement.replacement_preview())
                                .is_some_and(|view| {
                                    view.is_creature()
                                        && subtypes.iter().any(|subtype| view.has_subtype(subtype))
                                })
                        {
                            movement.counters.add(kind, amount);
                        }
                    }
                    continue;
                }
                if let Some((subtype, kind, amount, other)) = fragment
                    .controlled_subtype_entry_counters(|| {
                        self.state.players[source.controller.other().index()].life_lost_this_turn
                            > 0
                    })
                    && self.continuous_fragment_available(id, |f| std::ptr::eq(f, fragment))
                {
                    for movement in moves.iter_mut() {
                        if !movement.skipped
                            && movement.destination == Zone::Battlefield
                            && movement.controller == source.controller
                            && (!other || movement.before.reference != self.object_ref(id))
                            && self.entry_replacement_has_subtype(movement, subtype)
                        {
                            movement.counters.add(kind, amount);
                        }
                    }
                }
                let crate::cards::StaticAbilityFragment::OtherSubtypeEntryCounters(subtype) =
                    fragment
                else {
                    continue;
                };
                if !self.continuous_fragment_available(id, |f| {
                    matches!(
                        f,
                        crate::cards::StaticAbilityFragment::OtherSubtypeEntryCounters(s)
                            if s == subtype
                    )
                }) {
                    continue;
                }
                let count = self
                    .state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(other, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == source.controller
                            && self
                                .granted_subtypes(*other as CardId)
                                .has(object.card, subtype)
                    })
                    .count();
                for movement in moves.iter_mut() {
                    if movement.destination == Zone::Battlefield
                        && !movement.skipped
                        && movement.controller == source.controller
                        && movement.before.reference != self.object_ref(id)
                        && self.entry_replacement_has_subtype(movement, subtype)
                    {
                        movement.counters.add(
                            CounterKind::PlusOne,
                            u64::try_from(count).capacity("entry counter count exhausted"),
                        );
                    }
                }
            }
        }
        // Count only providers already on the battlefield. Evaluate each entrant
        // once, before the ordinary counter replacement and prohibition pass.
        if loyalty != [0; 2] {
            ability_evaluation::during_visit(self, || {
                legality_work::charge(moves.len());
                for movement in moves.iter_mut() {
                    let amount = loyalty[movement.controller.index()];
                    if amount == 0 || movement.skipped || movement.destination != Zone::Battlefield
                    {
                        continue;
                    }
                    let kinds = movement.prospective_kinds(self, |m| {
                        self.ghost_entry_preview(&m.replacement_preview())
                    });
                    if kinds & crate::cards::PLANESWALKER_KIND != 0 {
                        movement.counters.add(CounterKind::Loyalty, amount);
                    }
                }
            });
        }
        if chosen_providers.is_empty() {
            return;
        }
        // Resolve the entrant's characteristics once, even when multiple
        // copies picked the same creature type.
        for movement in moves {
            if movement.skipped || movement.destination != Zone::Battlefield {
                continue;
            }
            let Some(view) = self.ghost_entry_preview(&movement.replacement_preview()) else {
                continue;
            };
            if !view.is_creature() {
                continue;
            }
            let count = chosen_counters[view.controller.index()]
                .iter()
                .filter(|(subtype, _)| view.has_subtype(subtype))
                .fold(0u64, |total, (_, count)| {
                    total
                        .checked_add(*count)
                        .capacity("entry counters exhausted")
                });
            let provider_is_entrant = chosen_providers
                .get(&movement.before.reference)
                .is_some_and(|(controller, subtype)| {
                    view.controller == *controller && view.has_subtype(subtype)
                });
            let amount = count.saturating_sub(u64::from(provider_is_entrant));
            if amount != 0 {
                movement.counters.add(CounterKind::PlusOne, amount);
            }
        }
    }
}

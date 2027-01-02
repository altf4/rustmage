//! Directly authored, compile-time card behavior. No rules text is interpreted here.
use super::InitialCounters as Counters;
use super::*;

/// Additional material paid for each selected printed mode beyond the first.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalMaterialCost {
    DiscardCard,
    TapPermanent(SacrificeFilter),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub struct CardRules {
    pub deck_limit: Option<u8>,
    pub extras: &'static CardExtras,
    pub effect: Effect,
    pub triggers: &'static [TriggeredAbility],
    pub activated: &'static [ActivatedAbility],
    pub keywords: Keywords,
    pub enters: Counters,
    pub entry: EntryTapped,
    /// Fixed additional mana for each predeclared modal combination.
    pub mode_costs: Option<&'static [ManaCost]>,
    pub mode_material_cost: Option<ModalMaterialCost>,
    /// Number of printed modes in each predeclared combination. Single-mode
    /// selections omit this table.
    pub mode_counts: Option<&'static [u8]>,
    pub aura: Option<AuraSpec>,
    pub static_groups: &'static [StaticAbilityGroup],
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CardRules {
    pub const EMPTY: Self = Self {
        deck_limit: Some(4),
        extras: &CardExtras::EMPTY,
        effect: Effect::Unsupported,
        triggers: &[],
        activated: &[],
        keywords: Keywords::NONE,
        enters: Counters {
            plus_one: 0,
            minus_one: 0,
            stun: 0,
            loyalty: 0,
            lore: 0,
        },
        entry: EntryTapped::Never,
        mode_costs: None,
        mode_material_cost: None,
        mode_counts: None,
        aura: None,
        static_groups: &[],
    };
    pub const fn checked_effect(&self) -> Effect {
        assert!(
            self.extras.mutate.is_some() == (self.keywords.0 & Keywords::MUTATE.0 != 0),
            "mutate requires a keyword and its casting terms"
        );
        if let Some(spec) = self.extras.mutate {
            assert!(!spec.costs.is_empty() && matches!(self.effect, Effect::Creature(..)));
        }
        if self.extras.overload.is_some() {
            assert!(matches!(self.effect, Effect::Spell(..)));
        }
        if self.extras.fuse {
            assert!(self.extras.split_faces.is_some() && matches!(self.effect, Effect::Spell(..)));
        }
        let rooms = self.extras.dungeon_rooms;
        assert!(
            matches!(self.effect, Effect::Dungeon) != rooms.is_empty(),
            "only a dungeon has a room graph, and every dungeon needs one"
        );
        if !rooms.is_empty() {
            assert!(
                rooms.len() == self.triggers.len(),
                "each room needs its own trigger"
            );
            let mut i = 0;
            while i < rooms.len() {
                assert!(
                    !rooms[i].name.is_empty()
                        && matches!(self.triggers[i].condition, TriggerCondition::DungeonRoom)
                );
                let mut edge = 0;
                while edge < rooms[i].exits.len() {
                    let next = rooms[i].exits[edge] as usize;
                    assert!(
                        next > i && next < rooms.len(),
                        "dungeon arrows must lead to a later room"
                    );
                    edge += 1;
                }
                i += 1;
            }
        }
        if let Some(copy) = self.extras.entry_copy_options {
            assert!(
                self.extras.entry_copy.is_some(),
                "copy options need an entry copy"
            );
            if let EntryCopySource::BattlefieldWithTrigger { ability } = copy.source {
                let slot = ability as usize;
                assert!(
                    slot < self.triggers.len()
                        && matches!(
                            self.triggers[slot].condition,
                            TriggerCondition::CopiedTemplate(_)
                        ),
                    "entry copy needs a copiable trigger template"
                );
            }
            if let EntryCopySource::GraveyardCreature { exile_trigger } = copy.source {
                let slot = exile_trigger as usize;
                assert!(
                    slot < self.triggers.len(),
                    "graveyard copy needs a linked trigger slot"
                );
                assert!(
                    matches!(self.triggers[slot].condition, TriggerCondition::Reflexive),
                    "graveyard copy needs a reflexive trigger"
                );
            }
        }
        if let Some(EntryChoiceKind::NumberRange { minimum, maximum }) = self.extras.entry_choice {
            assert!(minimum <= maximum, "empty entry number range");
        }
        if let Some(ability) = self.extras.opening_hand_upkeep_trigger {
            assert!(
                (ability as usize) < self.triggers.len()
                    && matches!(
                        self.triggers[ability as usize].condition,
                        TriggerCondition::Reflexive
                    ),
                "opening hand reveal requires a delayed trigger template"
            );
        }
        let mode_count = match self.extras.entry_choice {
            Some(EntryChoiceKind::NamedModes(names)) => {
                assert!(!names.is_empty(), "named entry modes cannot be empty");
                assert!(
                    names.len() <= u16::MAX as usize + 1,
                    "too many named entry modes"
                );
                let mut index = 0;
                while index < names.len() {
                    assert!(!names[index].is_empty(), "named entry mode needs a label");
                    index += 1;
                }
                names.len()
            }
            _ => 0,
        };
        assert!(
            self.extras.entry_mode_counters.is_empty()
                || self.extras.entry_mode_counters.len() == mode_count,
            "counter bundles must match the entry modes"
        );
        let mut index = 0;
        while index < self.extras.entry_mode_triggers.len() {
            let (slot, mode) = self.extras.entry_mode_triggers[index];
            assert!(
                (slot as usize) < self.triggers.len(),
                "entry mode lacks trigger slot"
            );
            assert!((mode as usize) < mode_count, "invalid trigger entry mode");
            let mut previous = 0;
            while previous < index {
                assert!(
                    self.extras.entry_mode_triggers[previous].0 != slot,
                    "duplicate trigger entry mode"
                );
                previous += 1;
            }
            index += 1;
        }
        let mut group = 0;
        let mut replacement = 0;
        while group < self.static_groups.len() {
            let mut has_mode_gate = false;
            let mut fragment = 0;
            while fragment < self.static_groups[group].fragments.len() {
                if matches!(
                    self.static_groups[group].fragments[fragment],
                    StaticAbilityFragment::EntryMode(_)
                ) {
                    has_mode_gate = true;
                }
                fragment += 1;
            }
            let mut fragment = 0;
            while fragment < self.static_groups[group].fragments.len() {
                // Only these consumers currently consult group availability in
                // both real and speculative worlds. New families require their
                // own consumer integration and focused evidence before use.
                assert!(
                    !has_mode_gate
                        || matches!(
                            self.static_groups[group].fragments[fragment],
                            StaticAbilityFragment::EntryMode(_)
                                | StaticAbilityFragment::SourceEntryModeActivation { .. }
                                | StaticAbilityFragment::OpponentSpellTargetingControllerOrPermanentTax(_)
                                | StaticAbilityFragment::CreatureGroupBonus { .. }
                                | StaticAbilityFragment::CreatureGroupScaling { .. }
                                | StaticAbilityFragment::KeywordGrant(..)
                                | StaticAbilityFragment::CounterKeywords(..)
                                | StaticAbilityFragment::SaveOtherPlusOneCreatureFromDestruction
                                | StaticAbilityFragment::PlayLandFromGraveyard
                                | StaticAbilityFragment::AdditionalTriggers { .. }
                        ),
                    "entry mode fragment consumer is not integrated"
                );
                match self.static_groups[group].fragments[fragment] {
                    StaticAbilityFragment::Replacement(ability, _) => {
                        assert!(
                            ability as usize == replacement,
                            "printed replacements must be numbered in ability order"
                        );
                        replacement += 1;
                    }
                    StaticAbilityFragment::IntrinsicCreatureSubtypes(types) => {
                        assert!(
                            !types.is_empty()
                                && matches!(
                                    self.static_groups[group].first_layer,
                                    AbilityLayer::Type
                                ),
                            "intrinsic creature subtypes need a nonempty type-layer bundle"
                        );
                    }
                    StaticAbilityFragment::EntryMode(mode) => {
                        assert!((mode as usize) < mode_count, "invalid static entry mode");
                    }
                    StaticAbilityFragment::SourceEntryModeActivation { mode, ability } => {
                        assert!(
                            (mode as usize) < mode_count,
                            "invalid activation entry mode"
                        );
                        assert!(
                            (ability as usize) < self.activated.len(),
                            "entry mode lacks activation slot"
                        );
                        assert!(
                            matches!(
                                self.activated[ability as usize].origin,
                                ActivationOrigin::Battlefield
                            ),
                            "mode activation needs battlefield source"
                        );
                    }
                    StaticAbilityFragment::SourceCelebrationCreatureForm { activation, .. } => {
                        assert!(
                            matches!(self.static_groups[group].first_layer, AbilityLayer::Type),
                            "Celebration subtype replacement begins in the type layer"
                        );
                        assert!(
                            (activation as usize) < self.activated.len()
                                && matches!(
                                    self.activated[activation as usize].origin,
                                    ActivationOrigin::Battlefield
                                ),
                            "Celebration grant needs a battlefield activation slot"
                        );
                    }
                    grant @ (StaticAbilityFragment::OtherControlledSubtypeTapManaActivation {
                        ability,
                        ..
                    }
                    | StaticAbilityFragment::ControlledSubtypeActivation {
                        ability, ..
                    }) => {
                        assert!(matches!(
                            self.static_groups[group].first_layer,
                            AbilityLayer::Ability
                        ));
                        assert!((ability as usize) < self.activated.len());
                        let rules = &self.activated[ability as usize];
                        assert!(
                            matches!(rules.origin, ActivationOrigin::Battlefield),
                            "controlled subtype grants need a battlefield activation slot"
                        );
                        let untargeted = matches!(
                            rules.targets,
                            TargetPlan::Single(TargetSpec {
                                rule: TargetRule::None,
                                ..
                            })
                        );
                        let cost = rules.cost;
                        if matches!(
                            grant,
                            StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { .. }
                        ) || untargeted
                            && cost.loyalty.is_none()
                            && matches!(rules.program, [Instruction::AddMana(_)])
                        {
                            assert!(
                                matches!(rules.guard, ActivationGuard::Always)
                                    && cost.tap
                                    && !cost.discard
                                    && !cost.exile_self
                                    && cost.additional.is_none()
                                    && cost.remove.is_none()
                                    && cost.loyalty.is_none()
                                    && !rules.exhaust
                                    && !rules.once_per_turn
                                    && !rules.sorcery
                                    && !rules.cycling
                                    && matches!(rules.program, [Instruction::AddMana(_)])
                                    && untargeted,
                                "controlled subtype mana grants need an unconditional tap mana ability"
                            );
                        }
                    }
                    grant @ (StaticAbilityFragment::ControlledArtifactFood(ability)
                    | StaticAbilityFragment::OtherCreaturesFood(ability)
                    | StaticAbilityFragment::ControlledArtifactActivation(ability)) => {
                        assert!(
                            matches!(
                                (grant, self.static_groups[group].first_layer),
                                (
                                    StaticAbilityFragment::ControlledArtifactFood(_)
                                        | StaticAbilityFragment::OtherCreaturesFood(_),
                                    AbilityLayer::Type
                                ) | (
                                    StaticAbilityFragment::ControlledArtifactActivation(_),
                                    AbilityLayer::Ability
                                )
                            ),
                            "artifact activation grant begins in the wrong layer"
                        );
                        assert!(
                            (ability as usize) < self.activated.len()
                                && matches!(
                                    self.activated[ability as usize].origin,
                                    ActivationOrigin::Battlefield
                                ),
                            "artifact grant needs a battlefield activation slot"
                        );
                    }
                    grant @ (StaticAbilityFragment::GraveyardArtifactActivation(ability)
                    | StaticAbilityFragment::GraveyardCreatureScavenge(ability)
                    | StaticAbilityFragment::HandCreatureActivation(ability)) => {
                        assert!(matches!(
                            self.static_groups[group].first_layer,
                            AbilityLayer::Ability
                        ));
                        assert!(
                            (ability as usize) < self.activated.len()
                                && matches!(
                                    (grant, self.activated[ability as usize].origin),
                                    (
                                        StaticAbilityFragment::GraveyardArtifactActivation(_)
                                            | StaticAbilityFragment::GraveyardCreatureScavenge(_),
                                        ActivationOrigin::Graveyard
                                    ) | (
                                        StaticAbilityFragment::HandCreatureActivation(_),
                                        ActivationOrigin::Hand
                                    )
                                )
                        );
                        if matches!(grant, StaticAbilityFragment::GraveyardCreatureScavenge(_)) {
                            let template = self.activated[ability as usize];
                            assert!(
                                template.sorcery && template.cost.exile_self,
                                "scavenge requires a sorcery-speed self-exile activation"
                            );
                        }
                    }
                    StaticAbilityFragment::ControlledCreatureActivation(ability)
                    | StaticAbilityFragment::ControlledLandActivation(ability)
                    | StaticAbilityFragment::ControlledNontokenCreatureActivation(ability)
                    | StaticAbilityFragment::ControlledFaceDownCreatureActivation(ability) => {
                        assert!(matches!(
                            self.static_groups[group].first_layer,
                            AbilityLayer::Ability
                        ));
                        assert!(
                            (ability as usize) < self.activated.len()
                                && matches!(
                                    self.activated[ability as usize].origin,
                                    ActivationOrigin::Battlefield
                                ),
                            "controlled activation grant needs a battlefield activation slot"
                        );
                    }
                    _ => {}
                }
                fragment += 1;
            }
            group += 1;
        }
        assert!(
            self.activated.len() <= activation_slots::FIRST_RESERVED as usize,
            "authored activation slots overlap reserved engine templates"
        );
        if let Some(false) = self.extras.has_rules_abilities {
            assert!(
                self.triggers.is_empty()
                    && self.activated.is_empty()
                    && self.static_groups.is_empty()
                    && self.extras.entry_copy.is_none()
                    && self.extras.entry_exile_counters.is_none()
                    && self.extras.entry_link_graveyard_exile.is_none()
                    && self.extras.entry_processor.is_none(),
                "abilityless definition has rules abilities"
            );
            assert!(
                self.keywords.0 == 0 && self.aura.is_none(),
                "abilityless definition has keywords or enchant ability"
            );
        }
        assert!(
            !matches!(self.effect, Effect::Unsupported),
            "complete authored card lacks behavior"
        );
        let mut limit_index = 0;
        while limit_index < self.extras.activation_turn_limits.len() {
            let (slot, limit) = self.extras.activation_turn_limits[limit_index];
            assert!(
                (slot as usize) < self.activated.len(),
                "turn limit lacks activated slot"
            );
            assert!(limit > 1, "use once_per_turn for a single activation");
            let rules = self.activated[slot as usize];
            assert!(
                !rules.once_per_turn && !matches!(rules.guard, ActivationGuard::Boast),
                "conflicting activation limits"
            );
            let mut previous = 0;
            while previous < limit_index {
                assert!(
                    self.extras.activation_turn_limits[previous].0 != slot,
                    "duplicate activation turn limit"
                );
                previous += 1;
            }
            limit_index += 1;
        }
        let mut power_up_index = 0;
        while power_up_index < self.extras.power_up_abilities.len() {
            let slot = self.extras.power_up_abilities[power_up_index] as usize;
            assert!(
                slot < self.activated.len(),
                "Power-up slot lacks an activated ability"
            );
            assert!(
                !self.activated[slot].exhaust,
                "Power-up is distinct from Exhaust"
            );
            power_up_index += 1;
        }
        let mut reduction_index = 0;
        while reduction_index < self.extras.activation_target_reductions.len() {
            let (slot, _) = self.extras.activation_target_reductions[reduction_index];
            assert!(
                (slot as usize) < self.activated.len(),
                "target reduction lacks activated slot"
            );
            match self.activated[slot as usize].targets {
                TargetPlan::Single(spec) => assert!(
                    spec.min == 1 && spec.max == 1,
                    "target activation reduction requires one mandatory target"
                ),
                _ => panic!("target activation reduction requires one target group"),
            }
            reduction_index += 1;
        }
        let mut counter_reduction_index = 0;
        while counter_reduction_index < self.extras.activation_target_counter_discounts.len() {
            let (slot, _) =
                self.extras.activation_target_counter_discounts[counter_reduction_index];
            assert!(
                (slot as usize) < self.activated.len(),
                "target counter reduction lacks activated slot"
            );
            match self.activated[slot as usize].targets {
                TargetPlan::Single(spec) => assert!(
                    spec.min == 1 && spec.max == 1,
                    "target counter reduction requires one target"
                ),
                _ => panic!("target counter reduction requires one target group"),
            }
            counter_reduction_index += 1;
        }
        let mut color_reduction_index = 0;
        while color_reduction_index < self.extras.activation_target_color_discounts.len() {
            let (slot, _) = self.extras.activation_target_color_discounts[color_reduction_index];
            assert!(
                (slot as usize) < self.activated.len(),
                "target color reduction lacks activated slot"
            );
            match self.activated[slot as usize].targets {
                TargetPlan::Single(spec) => assert!(
                    spec.min == 1 && spec.max == 1,
                    "target color reduction requires one mandatory target"
                ),
                _ => panic!("target color reduction requires one target group"),
            }
            color_reduction_index += 1;
        }
        // A printed mana component opens the mana-ability payment window.
        // Reject zero-mana template flags copied into newly authored paid abilities.
        let mut index = 0;
        while index < self.activated.len() {
            let cost = &self.activated[index].cost;
            if self.activated[index].puts_source_on_library_bottom() {
                assert!(
                    !cost.sacrifice && !cost.exile_self && !cost.discard,
                    "library-bottom source cost cannot have another source departure"
                );
            }
            if !cost.mana_component {
                assert!(
                    cost.generic == 0,
                    "paid activation lacks mana payment window"
                );
                let mut color = 0;
                while color < 6 {
                    assert!(
                        cost.colored[color] == 0,
                        "paid activation lacks mana payment window"
                    );
                    color += 1;
                }
                let mut alternative = 0;
                while alternative < cost.alternatives.len() {
                    let mana = &cost.alternatives[alternative];
                    assert!(
                        mana.generic == 0,
                        "paid activation alternative lacks mana payment window"
                    );
                    let mut color = 0;
                    while color < 6 {
                        assert!(
                            mana.colored[color] == 0,
                            "paid activation alternative lacks mana payment window"
                        );
                        color += 1;
                    }
                    alternative += 1;
                }
            }
            index += 1;
        }
        if let Some(costs) = self.mode_costs {
            match self.effect {
                Effect::Modal(modes) => assert!(
                    costs.len() == modes.len(),
                    "modal additional-cost table mismatch"
                ),
                _ => panic!("modal costs require modal behavior"),
            }
        }
        if let Some(counts) = self.mode_counts {
            match self.effect {
                Effect::Modal(modes) => {
                    assert!(counts.len() == modes.len(), "modal count table mismatch")
                }
                _ => panic!("mode counts require modal behavior"),
            }
        }
        if self.mode_material_cost.is_some() {
            let Some(counts) = self.mode_counts else {
                panic!("modal material costs require positive printed mode counts");
            };
            assert!(
                self.extras.additional_cost.is_none(),
                "modal and fixed material costs conflict"
            );
            let mut index = 0;
            while index < counts.len() {
                assert!(
                    counts[index] > 0,
                    "modal material costs need at least one mode"
                );
                index += 1;
            }
        }
        if !self.extras.cast_mode_requirements.is_empty() {
            let Effect::Modal(modes) = self.effect else {
                panic!("mode requirements require modal behavior");
            };
            let mut index = 0;
            while index < self.extras.cast_mode_requirements.len() {
                assert!(
                    (self.extras.cast_mode_requirements[index].0 as usize) < modes.len(),
                    "mode requirement index outside modal behavior"
                );
                index += 1;
            }
        }
        self.effect
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub const fn generic(amount: u32) -> ManaCost {
    ManaCost {
        colored: [0; 6],
        generic: amount,
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub const fn one(rule: TargetRule) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(rule))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub const fn object(kinds: u16) -> TargetRule {
    TargetRule::permanent(kinds, TargetRelation::Any)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub struct CardExtras {
    pub draft: Option<DraftAbility>,
    /// Outside-game keyword, never a restriction on casting a main-deck card.
    pub companion: Option<CompanionCondition>,
    /// Printed total toxic value before copy exceptions and continuous effects.
    pub toxic: u32,
    /// The selected face has devoid. Its Oracle color mask is zero even with colored symbols.
    pub devoid: bool,
    pub snow: bool,
    /// Snow symbols in the cost of each listed printed activation.
    pub activation_snow_costs: &'static [(u16, u8)],
    /// Explicit source-audited absence/presence of rules abilities, including outside the battlefield.
    pub has_rules_abilities: Option<bool>,
    pub transforming_double_face: bool,
    /// Alternative mana cost to cast this physical card transformed from its owner’s graveyard.
    pub disturb_cost: Option<ManaCost>,
    pub meld_face: bool,
    pub as_transform: Option<AsTransformEffect>,
    pub bound_face: Option<DayNight>,
    /// If the game has no designation, it becomes day as this permanent enters.
    pub establishes_day_as_enters: bool,
    /// A mandatory as-entry replacement granting control to the prospective controller's opponent.
    pub enters_under_opponent_control: bool,
    /// Create this command-zone emblem as the permanent enters.
    pub linked_exile_emblem_as_enters: Option<Card>,
    pub dungeon_rooms: &'static [DungeonRoom],
    pub room: Option<&'static RoomSpec>,
    /// Static ability lines that apply only while this exact source is solved.
    pub solved_static_groups: &'static [u16],
    /// A Room half is a spell definition and has no physical deck identity.
    pub room_parent: Option<Card>,
    /// Spell halves of a nonpermanent split card, using their actual definitions.
    pub split_faces: Option<[Card; 2]>,
    pub split_parent: Option<Card>,
    /// CR 702.102. This split parent's own spell program resolves both halves
    /// in order, using the combined target plan and printed costs.
    pub fuse: bool,
    /// The split half with the two graveyard cast rules and stack-exit replacement.
    pub aftermath: bool,
    /// Alternate copiable characteristics of a spell cast prototyped (CR 718).
    pub prototype: Option<Card>,
    /// Underlying physical card of this single-faced prototype inset.
    pub prototype_parent: Option<Card>,
    /// Aura spell characteristics and the fixed portion of the bestow cost.
    /// Its X symbols are the same as the printed spell's.
    pub bestow: Option<(Card, ManaCost)>,
    /// Physical enchantment creature underlying a bestowed spell definition.
    pub bestow_parent: Option<Card>,
    pub life_x_cost: bool,
    pub spell_cannot_be_copied: bool,
    /// Capture the caster's modified-creature count at the completed cast event.
    pub record_modified_creatures_at_cast: bool,
    /// Record this spell's committed casts for Approach of the Second Sun.
    pub record_approach_cast: bool,
    /// Subtype whose presence among the caster's permanents is recorded after costs.
    pub cast_controlled_subtype: Option<&'static str>,
    /// Minimum cards in the caster's graveyard after this spell leaves its origin.
    pub cast_graveyard_minimum: u8,
    /// Cannot cast this spell during the caster's first three turns.
    pub cast_after_first_three_turns: bool,
    /// A restriction on casting this face from any zone, including during resolution.
    pub self_cast_guard: StepGuard,
    pub prepared_spell: Option<Card>,
    pub enters_prepared: bool,
    pub prepared_identity: Option<&'static str>,
    pub borrows_exiled_activations: bool,
    /// Immutable activated templates acquired only through an explicit grant.
    pub self_granted_activation_templates: &'static [u16],
    /// Attachment-granted templates that exile their exact grantor as a cost.
    pub attachment_activation_exile_costs: &'static [u16],
    /// Attachment-granted templates that sacrifice their exact grantor as a cost.
    pub attachment_activation_sacrifice_costs: &'static [u16],
    /// Granted activations that unattach this Equipment from their source as a cost.
    pub attachment_activation_unattach_costs: &'static [u16],
    pub named_activation_lock: bool,
    pub zone_replacement: Option<ZoneReplacementRule>,
    pub opening_hand_battlefield: bool,
    /// Delayed ability queued by revealing this exact card from the opening hand.
    pub opening_hand_upkeep_trigger: Option<u16>,
    /// Use the first upkeep of the game rather than the revealer's own first upkeep.
    pub opening_hand_first_global_upkeep: bool,
    /// Source-counter discounts for the specified nonmana activated slot.
    /// Slots bearing the Power-up keyword, independently limited per exact object.
    pub power_up_abilities: &'static [u16],
    pub power_up_additional_uses: u32,
    pub power_up_other_creature_reduction: u32,
    /// Other equivalents of the printed mana cost, for hybrid reduction choices.
    /// These are not alternative casting costs.
    pub power_up_mana_cost_alternatives: &'static [ManaCost],
    /// Printed slot and its fixed maximum activations per turn (two or more).
    pub activation_turn_limits: &'static [(u16, u8)],
    pub activation_target_reductions: &'static [(u16, TargetActivationReduction)],
    /// Generic cost reduced by the chosen target's counters of this kind.
    pub activation_target_counter_discounts: &'static [(u16, CounterKind)],
    /// Generic reduction per distinct color of the chosen permanent target.
    pub activation_target_color_discounts: &'static [(u16, u32)],
    pub activation_generic_reductions: &'static [(u16, ActivationGenericReduction)],
    pub activation_counter_discounts: &'static [(u16, CounterKind)],
    /// Reduce generic activation cost once per controlled permanent of this subtype.
    pub activation_subtype_discounts: &'static [(u16, &'static str)],
    pub activation_other_subtype_discounts: &'static [(u16, &'static str)],
    pub activation_put_counters: &'static [(u16, CounterKind, u64)],
    /// Optionally reveal this hand subtype, or already control it, to enter with a counter.
    pub entry_reveal_counter: Option<(&'static str, CounterKind)>,
    pub fixed_entry_counters: &'static [(CounterKind, u64)],
    pub battle_defense: u64,
    pub as_turned_face_up_counters: &'static [(CounterKind, TurnUpCounterAmount)],
    pub entry_choice: Option<EntryChoiceKind>,
    pub note_controller_life_as_enters: bool,
    /// CR 702.155: choose the initial lore and restrict chapter triggers on the entry turn.
    pub read_ahead: bool,
    /// (trigger slot, named-mode index), checked only at the triggering event.
    pub entry_mode_triggers: &'static [(u16, u16)],
    /// One bundle for each labeled entry mode, applied before counter replacements.
    pub entry_mode_counters: &'static [&'static [CounterKind]],
    pub entry_copy: Option<EntryCopySpec>,
    pub entry_copy_options: Option<&'static EntryCopyOptions>,
    /// Copiable keyword exceptions added by this as-entry copy replacement.
    pub entry_copy_keywords: Keywords,
    pub entry_exile_counters: Option<EntryExileCountersSpec>,
    /// Exile one matching card from the entrant's controller's graveyard as it enters.
    pub entry_link_graveyard_exile: Option<SearchFilter>,
    pub entry_processor: Option<EntryProcessorSpec>,
    pub devour: Option<DevourSpec>,
    pub tribute: Option<u8>,
    pub chosen_entry_counters: Option<CounterKind>,
    pub live_static_effects: &'static [LiveStaticEffect],
    /// Cast-time conditions for specified modal options.
    pub cast_mode_requirements: &'static [(u16, StatValue)],
    pub role: Option<RoleKind>,
    pub plot_cost: Option<ManaCost>,
    pub foretell_cost: Option<ManaCost>,
    pub suspend: Option<SuspendCost>,
    /// Number of X symbols in the intrinsic foretell alternative.
    pub foretell_x_symbols: u8,
    pub adventure_identity: Option<&'static str>,
    pub adventure_spell: Option<Card>,
    pub adventure_parent: Option<Card>,
    pub omen_spell: Option<Card>,
    pub omen_parent: Option<Card>,
    pub warp_cost: Option<ManaCost>,
    pub warp: Option<&'static WarpSpec>,
    pub blitz: Option<&'static BlitzSpec>,
    pub dash_cost: Option<ManaCost>,
    pub cleave: Option<&'static CleaveSpec>,
    pub overload: Option<&'static OverloadSpec>,
    pub awaken: Option<&'static AwakenSpec>,
    pub mutate: Option<&'static MutateSpec>,
    pub impending: Option<ImpendingSpec>,
    pub disguise_cost: Option<ManaCost>,
    pub disguise: Option<DisguiseSpec>,
    pub morph: Option<MorphSpec>,
    /// An alternative to a mana morph cost. Reveal a matching card in hand.
    pub reveal_morph: Option<ChoiceColor>,
    pub sneak_cost: Option<ManaCost>,
    pub sneak_costs: &'static [ManaCost],
    pub web_slinging_cost: Option<ManaCost>,
    /// Graveyard alternative paid by returning a creature you control.
    pub beam_me_up_cost: Option<ManaCost>,
    /// This physical card's owner may cast it from exile for its normal cost.
    pub self_exile_cast: bool,
    /// Graveyard alternative with an optional power-based creature tap.
    pub harmonize_cost: Option<ManaCost>,
    /// Variable symbols in the printed harmonize alternative (independent of the mana cost).
    pub harmonize_x_symbols: u8,
    pub mayhem_cost: Option<ManaCost>,
    pub mayhem_cost_alternatives: &'static [ManaCost],
    pub mayhem_land: bool,
    pub vehicle_stats: Option<Stats>,
    pub additional_cost: Option<AdditionalCost>,
    pub graveyard_counter_cost: Option<u16>,
    pub collect_evidence: Option<(u16, u32)>,
    pub bargain_reduction: Option<u32>,
    pub x_symbols: u8,
    /// A cast may declare at most the number of players still in the game.
    pub cast_x_at_most_players: bool,
    pub x_entry_counters: bool,
    pub x_complement_entry_counters: Option<(CounterKind, u32)>,
    pub teamwork: Option<TeamworkSpec>,
    pub blight: Option<BlightSpec>,
    pub kicker_cost: Option<ManaCost>,
    /// One additional generic X when kicked, independent of printed mana value.
    pub kicker_x_minimum: Option<u32>,
    /// Required number of selected modes when kicker is declined. A kicked spell may use any authored subset.
    pub unkicked_mode_count: Option<u8>,
    /// Two separate, once-only kicker costs in printed order.
    pub independent_kicker_costs: Option<[ManaCost; 2]>,
    pub waterbend_additional: Option<WaterbendAdditional>,
    pub kicker_additional_cost: Option<AdditionalCost>,
    pub gift: Option<GiftSpec>,
    /// +1/+1 counters added as this permanent enters for each paid kicker cost.
    pub kicked_entry_counters: u16,
    /// These abilities arrive with a kicked permanent and last for that incarnation.
    pub kicked_entry_keywords: Keywords,
    /// Mill this many cards per paid kicker cost before the permanent enters.
    pub entry_mill_per_kick: u16,
    pub offspring_cost: Option<ManaCost>,
    pub offspring_copy: Option<Card>,
    /// Mana and number of other graveyard cards exiled by the printed escape ability.
    pub escape_cost: Option<(ManaCost, u16)>,
    /// This face can be cast from its owner's graveyard by discarding a card.
    pub jump_start: bool,
    pub flashback_cost: Option<ManaCost>,
    /// A self-granted flashback cost active only in its owner's graveyard.
    pub flashback_condition: Option<StatValue>,
    pub flashback_cost_alternatives: &'static [ManaCost],
    pub flashback_additional: Option<AdditionalCost>,
    /// This spell's own printed casualty ability.
    pub casualty: Option<CasualtySpec>,
    pub target_cost_increase: Option<&'static TargetSpellIncrease>,
    /// Generic mana this spell costs in addition during a turn other than its caster's.
    pub off_turn_spell_surcharge: u32,
    /// Added to the spell's total cost for every target beyond the first.
    pub additional_target_mana: Option<ManaCost>,
    pub behold_cast: Option<BeholdCastSpec>,
    /// Reveal an eligible card from the caster's hand or increase the spell's cost.
    pub reveal_hand_subtype_or_pay: Option<RevealHandSubtypeCost>,
    pub cast_timing_grants_all_players: bool,
    pub cast_timing_requires_opponent_spell: bool,
    pub self_cast_timing: Option<SelfCastTiming>,
    pub cast_timing_guard: StepGuard,
    pub cost_alternatives: &'static [ManaCost],
    /// One printed Phyrexian symbol, included in the face's colored base cost.
    pub phyrexian_spell_symbol: Option<ChoiceColor>,
    /// Each symbol's primary color is included in the canonical colored base.
    pub phyrexian_spell_symbols: &'static [PhyrexianSymbol],
    /// Printed evoke routes, also present among the ordinary alternative costs.
    pub evoke_costs: &'static [ManaCost],
    /// Printed alternative mana cost available after an opponent lost life.
    pub spectacle_cost: Option<ManaCost>,
    pub cost_alternative_guard: Option<StepGuard>,
    pub mana_alternative_replaces_additional: bool,
    /// Alternative mana cost of the source's own graveyard permission.
    pub self_graveyard_alternative_mana: Option<ManaCost>,
    /// Additional generic mana to cast this card through its own graveyard permission.
    pub self_graveyard_generic_increase: Option<StatValue>,
    pub guarded_graveyard_alternative: Option<GuardedGraveyardAlternative>,
    /// Mandatory alternative to the printed nonmana additional cost, independent of the spell's mana base.
    pub additional_mana_alternative: Option<ManaCost>,
    pub kicked_targets: Option<TargetPlan>,
    /// The spell's complete target plan when its optional Bargain cost was paid.
    pub bargain_targets: Option<TargetPlan>,
    pub cast_entry_counters: &'static [(CounterKind, u64)],
    pub graveyard_cast_entry_counters: &'static [(CounterKind, u64)],
    pub hand_cast_entry_counters: &'static [(CounterKind, u64)],
    pub entry_counter_rules: &'static [EntryCounterRule],
    pub starting_loyalty: u64,
    pub exhaust_mask: u64,
    pub has_convoke: bool,
    pub has_improvise: bool,
    pub has_delve: bool,
    pub has_conspire: bool,
    pub uncounterable: bool,
    /// Only this spell with at least this chosen X cannot be countered.
    pub uncounterable_x_minimum: Option<u32>,
    /// This spell cannot be countered while its controller meets this live threshold.
    pub uncounterable_stat_minimum: Option<(StatValue, u16)>,
    /// This spell protects itself if its casting choices or history qualify by subtype.
    pub uncounterable_if_cast_with_revealed_or_controlled_subtype: bool,
    /// This Aura may enchant an artifact or a non-Aura enchantment.
    pub aura_artifact_or_non_aura_enchantment: bool,
    /// Live subtype accepted in addition to the listed kinds, or alone when the kind mask is zero.
    pub aura_kind_or_subtype: Option<&'static str>,
    /// This Aura can enchant only an object that is currently legendary.
    pub enchant_legendary: bool,
    pub enchant_basic: bool,
    /// Additional live enchant requirement, separate from spell targeting.
    pub enchant_restriction: Option<EnchantRestriction>,
    pub enchant_player: bool,
    pub flash_surcharge: Option<ManaCost>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CardExtras {
    /// Evoke is both an alternative casting cost and a reason to sacrifice
    /// the permanent on entry. Register the same prices for both checks.
    pub const fn evoke(costs: &'static [ManaCost]) -> Self {
        Self::evoke_with_cast_alternatives(0, costs)
    }

    /// Some spells also have ordinary hybrid payment options. Only the
    /// prices following those options qualify for the evoke trigger.
    pub const fn evoke_with_cast_alternatives(
        regular_options: usize,
        alternatives: &'static [ManaCost],
    ) -> Self {
        let (_, evoke_costs) = alternatives.split_at(regular_options);
        Self {
            cost_alternatives: alternatives,
            evoke_costs,
            ..Self::EMPTY
        }
    }

    /// Front face of a transforming card. Modal cards leave this flag off.
    pub const TRANSFORMING: Self = Self {
        transforming_double_face: true,
        ..Self::EMPTY
    };

    pub const EMPTY: Self = Self {
        draft: None,
        companion: None,
        toxic: 0,
        devoid: false,
        snow: false,
        activation_snow_costs: &[],
        has_rules_abilities: None,
        transforming_double_face: false,
        disturb_cost: None,
        meld_face: false,
        as_transform: None,
        bound_face: None,
        establishes_day_as_enters: false,
        enters_under_opponent_control: false,
        linked_exile_emblem_as_enters: None,
        dungeon_rooms: &[],
        room: None,
        solved_static_groups: &[],
        room_parent: None,
        split_faces: None,
        split_parent: None,
        fuse: false,
        aftermath: false,
        prototype: None,
        prototype_parent: None,
        bestow: None,
        bestow_parent: None,
        life_x_cost: false,
        spell_cannot_be_copied: false,
        record_modified_creatures_at_cast: false,
        record_approach_cast: false,
        cast_controlled_subtype: None,
        cast_graveyard_minimum: 0,
        cast_after_first_three_turns: false,
        self_cast_guard: StepGuard::Always,
        prepared_spell: None,
        enters_prepared: false,
        prepared_identity: None,
        borrows_exiled_activations: false,
        self_granted_activation_templates: &[],
        attachment_activation_exile_costs: &[],
        attachment_activation_sacrifice_costs: &[],
        attachment_activation_unattach_costs: &[],
        zone_replacement: None,
        opening_hand_battlefield: false,
        opening_hand_upkeep_trigger: None,
        opening_hand_first_global_upkeep: false,
        power_up_abilities: &[],
        power_up_additional_uses: 0,
        power_up_other_creature_reduction: 0,
        power_up_mana_cost_alternatives: &[],
        activation_turn_limits: &[],
        activation_target_reductions: &[],
        activation_target_counter_discounts: &[],
        activation_target_color_discounts: &[],
        activation_generic_reductions: &[],
        activation_counter_discounts: &[],
        activation_subtype_discounts: &[],
        activation_other_subtype_discounts: &[],
        activation_put_counters: &[],
        entry_reveal_counter: None,
        fixed_entry_counters: &[],
        battle_defense: 0,
        as_turned_face_up_counters: &[],
        cast_entry_counters: &[],
        graveyard_cast_entry_counters: &[],
        hand_cast_entry_counters: &[],
        named_activation_lock: false,
        entry_choice: None,
        note_controller_life_as_enters: false,
        read_ahead: false,
        entry_mode_triggers: &[],
        entry_mode_counters: &[],
        entry_copy: None,
        entry_copy_options: None,
        entry_copy_keywords: Keywords::NONE,
        entry_exile_counters: None,
        entry_link_graveyard_exile: None,
        entry_processor: None,
        devour: None,
        tribute: None,
        chosen_entry_counters: None,
        live_static_effects: &[],
        cast_mode_requirements: &[],
        role: None,
        plot_cost: None,
        foretell_cost: None,
        suspend: None,
        foretell_x_symbols: 0,
        adventure_identity: None,
        adventure_spell: None,
        adventure_parent: None,
        omen_spell: None,
        omen_parent: None,
        warp_cost: None,
        warp: None,
        blitz: None,
        dash_cost: None,
        cleave: None,
        overload: None,
        awaken: None,
        mutate: None,
        impending: None,
        disguise_cost: None,
        disguise: None,
        morph: None,
        reveal_morph: None,
        sneak_cost: None,
        sneak_costs: &[],
        web_slinging_cost: None,
        beam_me_up_cost: None,
        self_exile_cast: false,
        harmonize_cost: None,
        harmonize_x_symbols: 0,
        mayhem_cost: None,
        mayhem_cost_alternatives: &[],
        mayhem_land: false,
        vehicle_stats: None,
        additional_cost: None,
        graveyard_counter_cost: None,
        collect_evidence: None,
        bargain_reduction: None,
        x_symbols: 0,
        cast_x_at_most_players: false,
        x_entry_counters: false,
        x_complement_entry_counters: None,
        teamwork: None,
        blight: None,
        kicker_cost: None,
        kicker_x_minimum: None,
        unkicked_mode_count: None,
        independent_kicker_costs: None,
        waterbend_additional: None,
        kicker_additional_cost: None,
        gift: None,
        kicked_entry_counters: 0,
        kicked_entry_keywords: Keywords::NONE,
        entry_mill_per_kick: 0,
        offspring_cost: None,
        offspring_copy: None,
        escape_cost: None,
        jump_start: false,
        flashback_cost: None,
        flashback_condition: None,
        flashback_cost_alternatives: &[],
        flashback_additional: None,
        casualty: None,
        target_cost_increase: None,
        off_turn_spell_surcharge: 0,
        additional_target_mana: None,
        behold_cast: None,
        reveal_hand_subtype_or_pay: None,
        cast_timing_grants_all_players: false,
        cast_timing_requires_opponent_spell: false,
        self_cast_timing: None,
        cast_timing_guard: StepGuard::Always,
        cost_alternatives: &[],
        phyrexian_spell_symbol: None,
        phyrexian_spell_symbols: &[],
        evoke_costs: &[],
        spectacle_cost: None,
        cost_alternative_guard: None,
        mana_alternative_replaces_additional: false,
        self_graveyard_alternative_mana: None,
        self_graveyard_generic_increase: None,
        guarded_graveyard_alternative: None,
        additional_mana_alternative: None,
        kicked_targets: None,
        bargain_targets: None,
        entry_counter_rules: &[],
        starting_loyalty: 0,
        exhaust_mask: 0,
        has_convoke: false,
        has_improvise: false,
        has_delve: false,
        has_conspire: false,
        uncounterable: false,
        uncounterable_x_minimum: None,
        uncounterable_stat_minimum: None,
        uncounterable_if_cast_with_revealed_or_controlled_subtype: false,
        aura_artifact_or_non_aura_enchantment: false,
        aura_kind_or_subtype: None,
        enchant_legendary: false,
        enchant_basic: false,
        enchant_restriction: None,
        enchant_player: false,
        flash_surcharge: None,
    };
}

pub fn rules(card: Card) -> Option<&'static CardRules> {
    #[cfg(feature = "test-support")]
    if let Some(rules) = super::fixture_rules::rules(card) {
        return Some(rules);
    }
    super::generated::catalogue()
        .rules
        .get(card.index())
        .copied()
}
/// Missing identities have no optional abilities. Honor scenario overrides
/// through the same lookup as the rest of the authored rules.
pub(super) fn extras(card: Card) -> &'static CardExtras {
    rules(card).map_or(&CardExtras::EMPTY, |rules| rules.extras)
}

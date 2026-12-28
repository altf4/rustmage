const TREASURE: Instruction = Instruction::CreateTokens {
    players: PlayerSet::Each,
    token: Card::from_catalogue_id(5302),
    amount: AmountValue::Fixed(1),
    tapped: false,
};
const SACRIFICE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::Sacrifice,
    players: PlayerSet::Each,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 1,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
    amount: 1,
    optional_skip: None,
};
const DAMAGE: Instruction = Instruction::IncreaseDamageToPlayersOrBattlesThisTurn(2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrBattle,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "No modes",
                targets: TargetPlan::NONE,
                program: &[],
            },
            SpellMode {
                text: "Treasure",
                targets: TargetPlan::NONE,
                program: &[TREASURE],
            },
            SpellMode {
                text: "Sacrifice",
                targets: TargetPlan::NONE,
                program: &[SACRIFICE],
            },
            SpellMode {
                text: "Increase damage",
                targets: TargetPlan::NONE,
                program: &[DAMAGE],
            },
            SpellMode {
                text: "Treasure and sacrifice",
                targets: TargetPlan::NONE,
                program: &[TREASURE, SACRIFICE],
            },
            SpellMode {
                text: "Treasure and damage",
                targets: TargetPlan::NONE,
                program: &[TREASURE, DAMAGE],
            },
            SpellMode {
                text: "Sacrifice and damage",
                targets: TargetPlan::NONE,
                program: &[SACRIFICE, DAMAGE],
            },
            SpellMode {
                text: "All three modes",
                targets: TargetPlan::NONE,
                program: &[TREASURE, SACRIFICE, DAMAGE],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

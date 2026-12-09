const CHOOSE_CREATURE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberAnyPermanents,
    players: PlayerSet::Controller,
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
    optional_skip: Some(2),
};
const COUNTERS: Instruction = Instruction::PutRememberedPermanentCounters {
    kind: CounterKind::PlusOne,
    amount: 2,
};
const LIFELINK: Instruction = Instruction::GrantRememberedCreatures(Keywords::LIFELINK);
const DESTROY: Instruction = Instruction::DestroyCreaturesWithPowerAtMost(2);
const RECOVER: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnUpToGraveyardToHand { kinds: 1 },
    players: PlayerSet::Controller,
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
    amount: 2,
    optional_skip: Some(0),
};
const SACRIFICE: Instruction = Instruction::SacrificeGreatestPower;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counters and lifelink; Destroy small creatures",
            targets: TargetPlan::NONE,
            program: &[CHOOSE_CREATURE, COUNTERS, LIFELINK, DESTROY],
        },
        SpellMode {
            text: "Counters and lifelink; Recover creatures",
            targets: TargetPlan::NONE,
            program: &[CHOOSE_CREATURE, COUNTERS, LIFELINK, RECOVER],
        },
        SpellMode {
            text: "Counters and lifelink; Sacrifice greatest power",
            targets: TargetPlan::NONE,
            program: &[CHOOSE_CREATURE, COUNTERS, LIFELINK, SACRIFICE],
        },
        SpellMode {
            text: "Destroy small creatures; Recover creatures",
            targets: TargetPlan::NONE,
            program: &[DESTROY, RECOVER],
        },
        SpellMode {
            text: "Destroy small creatures; Sacrifice greatest power",
            targets: TargetPlan::NONE,
            program: &[DESTROY, SACRIFICE],
        },
        SpellMode {
            text: "Recover creatures; Sacrifice greatest power",
            targets: TargetPlan::NONE,
            program: &[RECOVER, SACRIFICE],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};

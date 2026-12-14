const CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    other: false,
    keywords: Keywords::NONE,
    nonland: false,
    source_only: false,
    tokens: None,
    subtype: None,
    artifact_enchantment_or_token: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::Opponent,
            amount: 1,
            optional_skip: None,
            filter: CREATURE,
        }],
    }],
    ..CardRules::EMPTY
};

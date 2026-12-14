const LAND: SacrificeFilter = SacrificeFilter {
    kinds: 2,
    keywords: Keywords::NONE,
    other: false,
    source_only: false,
    nonland: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnUpToPermanentsToHand { maximum: 2 },
            players: PlayerSet::Controller,
            filter: LAND,
            amount: 0,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

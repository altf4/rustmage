pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyardCreatureForZombieCopy,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    nonland: false,
                    other: false,
                    source_only: false,
                    keywords: Keywords::NONE,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::CreateRememberedCopiesWithKeywords(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};

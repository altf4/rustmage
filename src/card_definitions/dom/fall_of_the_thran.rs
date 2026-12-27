const RETURN_LANDS: &[Instruction] = &[Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnOwnGraveyardLands,
    players: PlayerSet::Each,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 2,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
    amount: 2,
    optional_skip: None,
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyKindsRememberControllers(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: RETURN_LANDS,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: RETURN_LANDS,
        },
    ],
    ..CardRules::EMPTY
};

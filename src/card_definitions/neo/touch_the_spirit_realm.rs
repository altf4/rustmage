pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White]))
            },
            one(TargetRule::ARTIFACT_OR_CREATURE),
            &[Instruction::BlinkUntilEndStep { under_owner: true }],
        )
    }],
    ..CardRules::EMPTY
};

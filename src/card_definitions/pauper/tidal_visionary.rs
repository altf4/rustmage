pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::CREATURE),
        &[
            Instruction::ChooseColor,
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Chosen,
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    )],
    ..CardRules::EMPTY
};

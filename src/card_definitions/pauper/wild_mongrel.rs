pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::ChooseColor,
            Instruction::SetColors {
                subject: Subject::Source,
                colors: ColorValue::Chosen,
                duration: AnimationDuration::EndOfTurn,
            },
        ],
    )],
    ..CardRules::EMPTY
};

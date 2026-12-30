pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(2)),
        &[Instruction::SetColors {
            subject: Subject::Source,
            colors: ColorValue::Fixed(0),
            duration: AnimationDuration::EndOfTurn,
        }],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::OPPONENT),
            &[
                Instruction::draw(2),
                Instruction::GainControl {
                    subject: Subject::Source,
                    controller: PlayerSet::Targeted,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::CommanderIdentity)]),
        ActivatedAbility::untargeted(
            ActivationCost::ZERO.with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};

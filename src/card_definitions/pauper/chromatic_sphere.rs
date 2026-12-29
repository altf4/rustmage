pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::AddMana(ManaProduction::any_color(1)),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};

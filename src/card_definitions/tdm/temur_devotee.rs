pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::AddMana(ManaProduction::Choice {
                mask: colors::BLUE | colors::RED | colors::GREEN,
                amount: 1,
            })],
        )
    }],
    keywords: Keywords::DEFENDER,
    ..CardRules::EMPTY
};

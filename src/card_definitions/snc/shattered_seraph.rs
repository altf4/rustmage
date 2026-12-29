pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::LAND),
            &[Instruction::GrantLandManaChoiceUntilSourceCast {
                colors: colors::WHITE | colors::BLUE | colors::BLACK,
            }],
        )
    }],

    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

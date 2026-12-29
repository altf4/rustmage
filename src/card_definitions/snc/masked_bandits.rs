pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::LAND),
            &[Instruction::GrantLandManaChoiceUntilSourceCast {
                colors: colors::BLACK | colors::RED | colors::GREEN,
            }],
        )
    }],

    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    ..CardRules::EMPTY
};

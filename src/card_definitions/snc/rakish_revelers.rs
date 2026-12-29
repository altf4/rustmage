pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::LAND),
            &[Instruction::GrantLandManaChoiceUntilSourceCast {
                colors: colors::WHITE | colors::RED | colors::GREEN,
            }],
        )
    }],

    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(7240),
        1,
    )])],
    ..CardRules::EMPTY
};

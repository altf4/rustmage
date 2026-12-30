pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::damage_players(PlayerSet::Opponent, 2),
        Instruction::scry(2),
    ])],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::LAND),
            &[Instruction::GrantLandManaChoiceUntilSourceCast {
                colors: colors::BLUE | colors::BLACK | colors::RED,
            }],
        )
    }],
    ..CardRules::EMPTY
};

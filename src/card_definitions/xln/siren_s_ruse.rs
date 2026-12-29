pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::BlinkFollowingPublicMoveRememberExiledSubtype(CreatureType::printed(
                "Pirate",
            )),
            Instruction::Draw(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};

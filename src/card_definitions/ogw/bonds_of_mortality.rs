pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[Instruction::affect_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::Opponent,
                kinds: CREATURE_KIND,
            },
            BattlefieldGroupEffect::RemoveKeywords(
                Keywords::HEXPROOF_ABILITIES.union(Keywords::INDESTRUCTIBLE),
            ),
        )],
    )],
    ..CardRules::EMPTY
};

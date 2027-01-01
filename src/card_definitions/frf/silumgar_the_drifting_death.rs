pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    keywords: Keywords::FLYING.union(Keywords::HEXPROOF),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Dragon",
            exclude: false,
        },
        &[Instruction::grow_group(
            BattlefieldGroup::ControlledBy {
                players: PlayerSet::EventPlayer,
                kinds: CREATURE_KIND,
            },
            -1,
            -1,
        )],
    )],
    ..CardRules::EMPTY
};

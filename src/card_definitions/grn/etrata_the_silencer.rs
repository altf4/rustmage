pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::permanent(
            CREATURE_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[
            Instruction::ExileTargetCardsWithCounter(CounterKind::Hit),
            Instruction::LoseGameIfExiledCardsWithCounter {
                players: PlayerSet::DamagedPlayer,
                kind: CounterKind::Hit,
                minimum: 3,
            },
            Instruction::ShuffleSourceIntoOwnerLibrary,
        ],
    }],

    ..CardRules::EMPTY
};

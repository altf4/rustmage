pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::CANT_BE_BLOCKED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::permanent(1, TargetRelation::DamagedPlayer)),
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

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 8),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: one(TargetRule::OPPONENT),
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(4),
                result: LibraryExile::Only,
            },
            Instruction::PutTargetPlayersExiledLandsOntoBattlefield,
        ],
    }],
    ..CardRules::EMPTY
};

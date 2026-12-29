pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::tap(&[
            Instruction::damage_players(PlayerSet::Controller, 2),
            Instruction::ExileTopLibraryRememberLinked {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantExiledResultPlay { next_turn: false },
        ])
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayCardExiledWithSource,
        &[Instruction::TransformSource],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

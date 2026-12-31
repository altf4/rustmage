pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Only,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDies,
            &[
                Instruction::may(2),
                Instruction::draw(1),
                Instruction::discard(1),
            ],
        ),
    ],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

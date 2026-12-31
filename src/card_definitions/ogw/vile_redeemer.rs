pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost {
                    generic: 0,
                    colored: [0, 0, 0, 0, 0, 1],
                })],
                1,
            ),
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(15990),
                amount: AmountValue::Stat(StatValue::ControlledNontokenCreaturesDiedThisTurn),
                tapped: false,
            },
        ],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

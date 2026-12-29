// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTurnedFaceUp,
            &[
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayer(
                        crate::engine::Player::P0,
                    ),
                    ability: 1,
                    once: false,
                },
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayer(
                        crate::engine::Player::P1,
                    ),
                    ability: 1,
                    once: false,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::create_tokens(Card::from_catalogue_id(5296), 1)],
        ),
    ],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec::fixed(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

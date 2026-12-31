pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red]))],
                    1,
                ),
                Instruction::CreateTokensThenCleanup {
                    token: Card::from_catalogue_id(12122),
                    amount: AmountValue::Fixed(1),
                    attacking: false,
                    cleanup: rustmage_card_types::engine::temporary_tokens::TokenCleanup::NextEndStepExile {
                        ability: 1,
                    },
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};

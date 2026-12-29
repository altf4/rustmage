pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::create_tokens(Card(5302), 1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::ExileTopLibrary {
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(3),
                result: LibraryExile::Grant(ExileGrant::play(ExileWindow::ThisTurn)),
            }],
        },
    ],
    ..CardRules::EMPTY
};

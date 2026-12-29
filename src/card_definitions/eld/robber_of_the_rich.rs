pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::OpponentHasMoreCardsInHand,
        },
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Opponent,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Grant(ExileGrant {
                payment: ExilePayment::AnyColor,
                ..ExileGrant::cast(ExileWindow::AfterAttackingWith("Rogue"))
            }),
        }],
    )],
    ..CardRules::EMPTY
};

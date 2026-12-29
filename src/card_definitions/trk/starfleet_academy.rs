// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::AddManaChosenScaled {
                players: PlayerSet::Controller,
                amount: AmountValue::Stat(StatValue::DistinctControlledCreatureTypesExcept("Borg")),
            }],
        ),
    ],
    ..CardRules::EMPTY
};

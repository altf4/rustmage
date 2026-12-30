// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(5)),
            &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::ALL,
                amount: &StatValue::DistinctControlledCreatureTypesExcept("Borg"),
            })],
        ),
    ],
    ..CardRules::EMPTY
};

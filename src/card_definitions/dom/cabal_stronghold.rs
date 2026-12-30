const BASIC_SWAMPS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Swamp"),
    basic: true,
    ..CountFilter::controlled(LAND_KIND)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)),
            &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::BLACK,
                amount: &BASIC_SWAMPS,
            })],
        ),
    ],
    ..CardRules::EMPTY
};

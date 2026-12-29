const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
const BASIC_SWAMPS: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Swamp"),
    basic: true,
    ..CountFilter::controlled(LAND_KIND)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::TAP,
            program: &[Instruction::AddMana(ManaProduction::colorless(1))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: colors::BLACK,
                amount: &BASIC_SWAMPS,
            })],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};

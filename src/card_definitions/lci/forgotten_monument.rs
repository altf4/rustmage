const TAP_COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP_COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                life: 1,
                ..TAP_COLORLESS.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP_COLORLESS
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::OtherControlledSubtypeTapManaActivation {
                subtype: "Cave",
                ability: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

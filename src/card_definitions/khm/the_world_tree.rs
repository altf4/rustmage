const TAP: ActivatedAbility = ActivatedAbility::TAP_GREEN;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [2, 2, 2, 2, 2, 0],
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("God"),
                u64::MAX,
                false,
            ))],
            ..TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                kinds: 2,
                condition: StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_LANDS,
                    minimum: 6,
                },
                production: ManaProduction::Choice {
                    mask: 31,
                    amount: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

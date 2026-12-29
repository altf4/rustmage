const TAP: ActivatedAbility = ActivatedAbility::TAP_GREEN;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(
                    0,
                    &[
                        ChoiceColor::White,
                        ChoiceColor::White,
                        ChoiceColor::Blue,
                        ChoiceColor::Blue,
                        ChoiceColor::Black,
                        ChoiceColor::Black,
                        ChoiceColor::Red,
                        ChoiceColor::Red,
                        ChoiceColor::Green,
                        ChoiceColor::Green,
                    ],
                ))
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
        fragments: &[StaticAbilityFragment::TapMana {
            recipients: ManaRecipients::Controlled(LAND_KIND),
            condition: Some(StatValue::AtLeast {
                value: &StatValue::CONTROLLER_LANDS,
                minimum: 6,
            }),
            production: ManaProduction::any_color(1),
        }],
    }],
    ..CardRules::EMPTY
};

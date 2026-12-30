pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        ActivatedAbility::TAP_GREEN,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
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
            .with_self_sacrifice(),
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Subtype("God"),
                u64::MAX,
                false,
            ))],
        ),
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

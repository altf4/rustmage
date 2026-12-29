pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Werewolf")],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::tap_mana(
                ManaRecipients::ControlledKindAndSubtype {
                    kinds: CREATURE_KIND,
                    subtype: "Human",
                },
                ManaProduction::SourceColors,
            )],
        },
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Green],
            ))
        },
        &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            1,
        )],
    )],
    ..CardRules::EMPTY
};

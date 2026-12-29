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
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            colored: [1, 0, 0, 0, 1, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::put_group_counters(
            BattlefieldGroup::YOUR_CREATURES,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};

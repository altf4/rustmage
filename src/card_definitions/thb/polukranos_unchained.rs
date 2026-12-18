const PREVENT: ReplacementSpec =
    ReplacementSpec::PreventSelfDamageAndRemoveCounters(CounterKind::PlusOne);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 1, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[Instruction::FightSource],
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 12,
                otherwise: 6,
            },
        }],
        replacement_effects: &[PREVENT],
        escape_cost: Some((
            ManaCost {
                generic: 4,
                colored: [0, 0, 1, 0, 1, 0],
            },
            6,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

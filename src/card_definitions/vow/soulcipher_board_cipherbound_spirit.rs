pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        fixed_entry_counters: &[(CounterKind::Omen, 3)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 2,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::Keep,
            },
            look: LibraryLook::Fixed(2),
            destination: LibraryPickDestination::Graveyard,
            public: false,
            maximum_mana_value: None,
        })],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureCardEntersYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Omen,
                skip: 0,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Omen),
                minimum: 1,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};

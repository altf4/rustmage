const PREVENT: ReplacementSpec =
    ReplacementSpec::PreventSelfDamageAndRemoveCounters(CounterKind::PlusOne);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Black, ChoiceColor::Green],
        )),
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::FightSource],
    )],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::IfEscaped {
                escaped: 12,
                otherwise: 6,
            },
        }],
        escape_cost: Some((
            ManaCost::with_symbols(4, &[ChoiceColor::Black, ChoiceColor::Green]),
            6,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

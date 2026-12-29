// Directly authored from the pinned Oracle and XMage implementation.
const INCREASE: ReplacementSpec = ReplacementSpec::Counters {
    filter: ReplacementFilter::PermanentWithAnyKinds(CREATURE_KIND | ARTIFACT_KIND),
    kind: Some(CounterKind::PlusOne),
    factor: 1,
    add: 1,
    effects_only: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, INCREASE)],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
                },
                one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};

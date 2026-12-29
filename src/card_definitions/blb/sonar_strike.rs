const TAPPED_CREATURE: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: CREATURE_KIND,
    tapped: true,
    ..ObjectTarget::ANY
});
const CONTROLS_BAT: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Bat"),
    ..CountFilter::controlled(0)
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
            TAPPED_CREATURE,
        ])),
        &[
            Instruction::damage(4),
            Instruction::If {
                guard: StepGuard::at_least(CONTROLS_BAT, 1),
                skip: 1,
            },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};

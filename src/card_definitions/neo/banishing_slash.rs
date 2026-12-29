pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                object(16 | 32),
                TargetRule::Object(ObjectTarget {
                    kinds: 1,
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
            ]),
        ),
        &[
            Instruction::DESTROY,
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(16))),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(32))),
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(7493), 1),
        ],
    ),
    ..CardRules::EMPTY
};

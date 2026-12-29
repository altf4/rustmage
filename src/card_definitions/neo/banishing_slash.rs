pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::Union(&[
                TargetRule::ARTIFACT_OR_ENCHANTMENT,
                TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    tapped: true,
                    ..ObjectTarget::ANY
                }),
            ]),
        ),
        &[
            Instruction::DESTROY,
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                    ARTIFACT_KIND,
                ))),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter::controlled(
                    ENCHANTMENT_KIND,
                ))),
                minimum: 1,
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(7493), 1),
        ],
    ),
    ..CardRules::EMPTY
};

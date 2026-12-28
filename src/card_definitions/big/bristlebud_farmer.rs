// Directly authored from the paired complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::create_tokens(Card(5246), 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        subtype: Some("Food"),
                        ..SacrificeFilter::ANY
                    },
                    2,
                ),
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
                Instruction::may_recover_milled(MilledFilter::Permanent),
            ],
        },
    ],
    ..CardRules::EMPTY
};

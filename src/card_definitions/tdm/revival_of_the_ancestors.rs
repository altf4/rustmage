// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5243), 3)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::between(1, 3, TargetRule::YOUR_CREATURE),
            program: &[Instruction::DistributeCounters {
                total: AmountValue::Fixed(3),
                kind: CounterKind::PlusOne,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::TRAMPLE.union(Keywords::LIFELINK),
            )],
        ),
    ],
    ..CardRules::EMPTY
};

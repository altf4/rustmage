const ATTACK_MODES: &[SpellMode] = &[
    SpellMode::untargeted(
        "Create a tapped and attacking Rabbit",
        &[Instruction::CreateTokensAttacking {
            token: Card(5285),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    ),
    SpellMode::untargeted(
        "Attacking creatures you control get +1/+1 until end of turn",
        &[Instruction::grow_group(
            BattlefieldGroup::YOUR_ATTACKERS,
            1,
            1,
        )],
    ),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::CreateCopyTokenWithExceptions {
                subject: Subject::Source,
                amount: 1,
                exceptions: CopyExceptions {
                    base: Some((1, 1)),
                    ..CopyExceptions::NONE
                },
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YouAttack,
            &[Instruction::modal(ATTACK_MODES)],
        ),
    ],
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

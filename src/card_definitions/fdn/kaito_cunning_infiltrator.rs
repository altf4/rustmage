// Direct typed behavior from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Loyalty,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(1),
                TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
                &[
                    Instruction::cannot_be_blocked(Subject::Targets),
                    Instruction::draw(1),
                    Instruction::discard(1),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-2),
                &[Instruction::create_tokens(Card::KaitoNinjaToken, 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-9),
                &[Instruction::CreateEmblem(Card::KaitoEmblem)],
            )
        },
    ],
    ..CardRules::EMPTY
};

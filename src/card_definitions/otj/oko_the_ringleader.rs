// Complete Oracle and pinned XMage behavior; admission awaits gameplay validation.
const fn loyalty(amount: i32) -> ActivationCost {
    ActivationCost {
        loyalty: Some(amount),
        ..ActivationCost::ZERO
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        program: &[Instruction::BecomeCopy(InPlaceCopySpec {
            recipient_group: None,
            blueprint_group: 0,
            overrides: crate::engine::CopyOverrides {
                name: None,
                legendary: None,
                kinds: None,
                types: None,
                keywords: Keywords::HEXPROOF,
            },
            add_kinds: 0,
            base: None,
            next_turn: false,
        })],
    }],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(1),
                &[
                    Instruction::draw(2),
                    Instruction::If {
                        guard: StepGuard::CommittedCrimeThisTurn,
                        skip: 2,
                    },
                    Instruction::discard(1),
                    Instruction::Skip(1),
                    Instruction::discard(2),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                loyalty(-1),
                &[Instruction::create_tokens(Card(5474), 1)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(loyalty(-5), &[Instruction::CopyOtherControlledNonlands])
        },
    ],
    ..CardRules::EMPTY
};

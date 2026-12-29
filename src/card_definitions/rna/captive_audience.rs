// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        enters_under_opponent_control: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Your life total becomes 4.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::SetControllerLife(ResolvedStatValue::Fixed(4))],
                },
                SpellMode {
                    text: "Discard your hand.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::DiscardHand(PlayerSet::Controller)],
                },
                SpellMode {
                    text: "Each opponent creates five 2/2 black Zombie creature tokens.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::CreateTokens {
                        players: PlayerSet::Opponent,
                        token: Card::from_catalogue_id(5258),
                        amount: AmountValue::Fixed(5),
                        tapped: false,
                    }],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};

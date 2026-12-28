// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::ModifyCreatures {
                creatures: CreatureSet::Matching(&[CreatureFilter {
                    subtype: Some("Dinosaur"),
                    ..CreatureFilter::OTHER_YOURS
                }]),
                power: 1,
                toughness: 1,
                keywords: Keywords::FLYING,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5492),
                amount: AmountValue::ChosenX,
                tapped: false,
            }],
        },
    ],
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

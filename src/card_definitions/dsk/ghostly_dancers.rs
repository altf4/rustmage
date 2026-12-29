use crate::engine::{RoomOperation, RoomSelection};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::IfRoomDoorAvailable {
                    selection: RoomSelection::Controlled,
                    operation: RoomOperation::Unlock,
                    skip: 4,
                },
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnGraveyardToHand {
                        kinds: ENCHANTMENT_KIND,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: Some(1),
                },
                Instruction::Skip(3),
                Instruction::ChooseRoomDoor {
                    selection: RoomSelection::Controlled,
                    operation: RoomOperation::Unlock,
                },
                Instruction::Skip(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnGraveyardToHand {
                        kinds: ENCHANTMENT_KIND,
                    },
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Eerie,
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(
                // White 3/1 flying Spirit Token
                Card::from_catalogue_id(5672),
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};

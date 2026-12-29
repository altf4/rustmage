// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colored(ChoiceColor::Red, 2),
                quality: &ManaQuality::restricted(ManaRestriction::RoomSpellOrUnlockDoor),
            })],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfDoorUnlocked(RoomDoor::Right),
            &[Instruction::CreateSizedToken {
                token: Card::from_catalogue_id(5675),
                size: AmountValue::Stat(StatValue::UnlockedRoomDoors),
            }],
        ),
    ],
    extras: &CardExtras {
        room: Some(&RoomSpec {
            halves: [Card::from_catalogue_id(5657), Card::from_catalogue_id(5658)],
            triggers: &[(0, RoomDoor::Left), (1, RoomDoor::Right)],
            static_groups: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

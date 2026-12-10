const ANOTHER_NONLAND: TargetPlan = one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: true,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: ANOTHER_NONLAND,
            program: &[Instruction::PhaseOutTargetWhileSourceControlled],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: ANOTHER_NONLAND,
            program: &[Instruction::PhaseOutTargetWhileSourceControlled],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DestroyCreaturesRememberControllers,
                Instruction::CreateTokensForDestroyedCreatures(Card::from_catalogue_id(6977)),
            ],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

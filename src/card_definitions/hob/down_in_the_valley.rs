// Direct typed behavior from the full pinned Oracle and XMage implementation.
const ELVES: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Elf"),
    ..BattlefieldFilter::YOURS
}];
const ELF_BOOST: &[Instruction] = &[
    Instruction::affect_group(
        ELVES,
        BattlefieldGroupEffect::Grow {
            power: 1,
            toughness: 0,
            amount: AmountValue::Fixed(1),
        },
    ),
    Instruction::affect_group(ELVES, BattlefieldGroupEffect::Grant(Keywords::VIGILANCE)),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantSourcePermanentTrigger(4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: ELF_BOOST,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::NONE,
            program: ELF_BOOST,
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::LandEntersYou),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card(5297), 1)],
        },
    ],
    ..CardRules::EMPTY
};

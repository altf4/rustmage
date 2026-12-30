// Direct typed behavior from the full pinned Oracle and XMage implementation.
const ELVES: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Elf"),
    ..BattlefieldFilter::YOURS
}];
const ELF_BOOST: &[Instruction] = &[
    Instruction::grow_group(BattlefieldGroup::Matching(ELVES), 1, 0),
    Instruction::grant_group(BattlefieldGroup::Matching(ELVES), Keywords::VIGILANCE),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::BasicLand,
                1,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::GrantSourcePermanentTrigger(4)],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, ELF_BOOST),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 4 }, ELF_BOOST),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::LANDFALL),
            &[Instruction::create_tokens(Card(5297), 1)],
        ),
    ],
    ..CardRules::EMPTY
};

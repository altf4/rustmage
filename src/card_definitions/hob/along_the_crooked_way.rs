const MENACE_RECIPIENTS: &[BattlefieldFilter] = &[
    BattlefieldFilter {
        subtype: Some("Goblin"),
        ..BattlefieldFilter::YOURS
    },
    BattlefieldFilter {
        subtype: Some("Orc"),
        ..BattlefieldFilter::YOURS
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureCardLeavesYourGraveyard,
            &[
                Instruction::ensure_army(Card::GoblinArmyToken),
                Instruction::amass(&["Goblin"], 1),
            ],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black])),
        &[Instruction::grant_group(
            BattlefieldGroup::Matching(MENACE_RECIPIENTS),
            Keywords::MENACE,
        )],
    )],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::EntryChosenPermanentKeywords(Keywords::FLYING),
            StaticAbilityFragment::EntryChosenPermanentBonus(Stats {
                power: 3,
                toughness: 3,
            }),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeEntryChosenPermanent],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OtherControlledCreature),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

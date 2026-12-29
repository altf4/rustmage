pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Vampire"]),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEachTopWithCollectionCounter],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayCollectedExileOnceEachTurn],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 2,
                colored: [0, 0, 3, 0, 0, 0],
            },
            ManaCost {
                generic: 2,
                colored: [0, 1, 2, 0, 0, 0],
            },
            ManaCost {
                generic: 2,
                colored: [0, 1, 1, 1, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

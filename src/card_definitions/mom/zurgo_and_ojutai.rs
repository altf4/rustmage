pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: StatValue::SourceEnteredThisTurn,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCombatDamageCohort("Dragon"),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(3),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomAny,
                },
            )),
            Instruction::MayReturnCombatDamageContributor,
        ],
    }],
    ..CardRules::EMPTY
};

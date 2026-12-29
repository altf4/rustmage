pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Storied],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ConditionalCreatureModifier {
                condition: StatValue::HasEnduringStory,
                modifier: StaticModifier {
                    own_turn: false,
                    requires_life_gain: false,
                    filter: CreatureFilter::YOURS,
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                },
            }],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::nontoken_subtypes(&["Dwarf"]),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(5407), 1)],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Search for up to three land cards.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Search(SearchSpec {
                    filter: SearchFilter::Land,
                    maximum: 3,
                    destination: SearchDestination::Hand,
                    tapped: false,
                    reveal: true,
                })],
            },
            SpellMode {
                text: "Create an X/X green Spirit creature token.",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateSizedToken {
                    token: Card(7502),
                    size: AmountValue::Stat(StatValue::Count(CountFilter {
                        zone: CountZone::Battlefield,
                        relation: 0,
                        kind: 2,
                        exclude: 0,
                        subtype: None,
                        basic: false,
                        other: false,
                        cards_only: false,
                    })),
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Search for up to three land cards.",
                targets: TargetPlan::NONE,
                program: &[Instruction::search(SearchSpec::reveal_to_hand(
                    SearchFilter::Land,
                    3,
                ))],
            },
            SpellMode {
                text: "Create an X/X green Spirit creature token.",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateSizedToken {
                    token: Card(7502),
                    size: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

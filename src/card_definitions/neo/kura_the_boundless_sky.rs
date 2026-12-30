pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility::dies(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Search for up to three land cards.",
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Land,
                3,
            ))],
        ),
        SpellMode::untargeted(
            "Create an X/X green Spirit creature token.",
            &[Instruction::CreateSizedToken {
                token: Card(7502),
                size: AmountValue::Stat(StatValue::CONTROLLER_LANDS),
            }],
        ),
    ])])],
    ..CardRules::EMPTY
};

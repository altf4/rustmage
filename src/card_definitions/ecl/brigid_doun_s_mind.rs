// Back face of Brigid, Clachan's Heart; not a separately playable card.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    deck_limit: None,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    0,
                    &[ChoiceColor::White],
                ))],
                1,
            ),
            Instruction::TransformSource,
        ],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::WHITE | colors::GREEN,
            amount: &StatValue::Count(CountFilter {
                other: true,
                ..CountFilter::controlled(CREATURE_KIND)
            }),
        },
    )])],
    ..CardRules::EMPTY
};

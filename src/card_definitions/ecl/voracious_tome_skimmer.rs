// Direct typed behavior; full Oracle and pinned XMage dependencies reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DuringOpponentsTurn(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[Instruction::may_pay_life(1, 1), Instruction::draw(1)],
    )],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Black, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Black],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

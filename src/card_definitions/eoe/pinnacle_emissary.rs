const BLUE: ManaCost = ManaCost::with_symbols(0, &[ChoiceColor::Blue]);
const RED: ManaCost = ManaCost::with_symbols(0, &[ChoiceColor::Red]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        warp: Some(&WarpSpec {
            alternatives: &[BLUE, RED],
            ..WarpSpec::fixed(BLUE)
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5537), 1)],
    )],
    ..CardRules::EMPTY
};

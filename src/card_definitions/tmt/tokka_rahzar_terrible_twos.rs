// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpentBelowValue(&TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[Instruction::damage_players(PlayerSet::CastingPlayer, 3)],
    )],
    extras: &CardExtras {
        uncounterable: true,
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::Black; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::REACH.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ManaSpent {
            minimum: 0,
            increment: false,
            event: &TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
        },
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::ColorsSpent,
                keywords: Keywords::NONE,
            },
        )],
    )],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ColorsSpent,
        }],
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::Red; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Red; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

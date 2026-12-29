// Complete Oracle and pinned TheDestructionOfPraxis.java reviewed. X is
// sampled once for the global modifier and the six-name token threshold.
const DISTINCT_OWN_LANDS: StatValue = StatValue::DistinctNames(CountFilter::controlled(LAND_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::Stat(DISTINCT_OWN_LANDS)),
            Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: -1,
                    toughness: -1,
                    amount: AmountValue::RememberedCount,
                    keywords: Keywords::NONE,
                },
            ),
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 6,
                skip: 1,
            },
            Instruction::create_tokens(Card(6010), 2),
        ],
    ),
    ..CardRules::EMPTY
};

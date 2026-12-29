// Pinned Oracle and complete XMage class: distinct land names are counted at resolution.
const LAND_NAMES: StatValue = StatValue::DistinctNames(CountFilter::controlled(LAND_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, AmountValue::Stat(LAND_NAMES)),
            Instruction::NoMaximumHandSizeUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};

// Direct typed behavior from the paired Oracle and pinned XMage sources.
const RAID: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Attacked,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, RAID)],
    }],
    extras: &CardExtras {
        cost_reductions: &[RAID],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

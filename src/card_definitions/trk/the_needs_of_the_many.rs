// Complete Oracle reviewed; pinned XMage has no class. The sacrifice is a
// committed casting cost; the three protections have independent durations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            ),
            Instruction::PlayerHexproofThisTurn,
            Instruction::PreventPlayerDamageThisTurn,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

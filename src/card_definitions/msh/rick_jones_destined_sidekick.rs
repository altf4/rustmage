// Complete typed behavior; select from exact first public destinations of this mill.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(generic(3)),
        &[
            Instruction::mill(PlayerSet::Controller, 4),
            Instruction::may_recover_milled(MilledFilter::KindsOrSubtype {
                kinds: ENCHANTMENT_KIND,
                subtype: "Hero",
            }),
        ],
    )],
    ..CardRules::EMPTY
};

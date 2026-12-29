// Direct typed behavior from complete pinned Oracle/XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(
            1,
            2,
            TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
        ),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    extras: &CardExtras {
        sneak_costs: &[ManaCost::with_symbols(1, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::graveyard(CREATURE_KIND | PLANESWALKER_KIND, TargetRelation::Any),
        ),
        &[
            Instruction::DamagePlayers(
                PlayerSet::Controller,
                AmountValue::TargetCardsTotalManaValue(0),
            ),
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
        ],
    ),
    ..CardRules::EMPTY
};

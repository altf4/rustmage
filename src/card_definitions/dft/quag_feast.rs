// Full pinned Oracle and XMage: choose before milling, compare at resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CreatureOrVehicle(CastRelation::Any),
            object(PLANESWALKER_KIND),
        ])),
        &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::DestroyTargetsAtMostManaValue(AmountValue::Stat(StatValue::Count(
                CountFilter::in_your_graveyard(0),
            ))),
        ],
    ),
    ..CardRules::EMPTY
};

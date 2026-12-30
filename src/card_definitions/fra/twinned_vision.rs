// Direct Oracle and pinned XMage behavior; gated pending rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfNotCastFromHand { skip: 2 },
            Instruction::draw(2),
            Instruction::Skip(1),
            Instruction::draw(1),
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Blue])],
        flashback_cost: Some(ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2])),
        flashback_cost_alternatives: &[
            ManaCost::with_symbols(1, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(1, &[ChoiceColor::Red; 2]),
        ],
        flashback_additional: Some(AdditionalCost::DISCARD),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

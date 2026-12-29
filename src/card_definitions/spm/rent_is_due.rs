// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::TapPermanents(2),
                    any: &[
                        CostMatch::Kinds(CREATURE_KIND),
                        CostMatch::Subtype("Treasure"),
                    ],
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(2),
                optional_skip: Some(2),
            },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::SacrificeSource,
        ],
    }],
    ..CardRules::EMPTY
};

// Direct typed behavior from the paired Oracle and pinned XMage sources.
// A kindred Rat can receive the power modifier before it becomes a creature.
const RATS: CountFilter = CountFilter {
    subtype: Some("Rat"),
    ..CountFilter::controlled(0)
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(5323), 2),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::Count(RATS), 5),
                skip: 1,
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Rat")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};

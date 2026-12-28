// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::Destroy,
            Instruction::MayTargetController { skip: 1 },
            Instruction::SearchFor {
                player: PlayerSet::TargetController,
                required: false,
                spec: SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true),
            },
        ],
    }],
    ..CardRules::EMPTY
};

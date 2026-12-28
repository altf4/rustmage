// Oracle and official Star Trek release notes; no pinned XMage class exists.
const MATERIAL: SacrificeFilter = SacrificeFilter {
    kinds: 17,
    ..SacrificeFilter::OTHER_CREATURE
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeForManaValue {
                filter: MATERIAL,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    }],
    extras: &CardExtras {
        self_exile_cast: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

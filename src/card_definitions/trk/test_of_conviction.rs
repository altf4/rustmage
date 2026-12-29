// Oracle and pinned XMage reviewed. Mode targets are chosen during announcement.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Battle Stations — counter each creature you control",
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        },
        SpellMode {
            text: "Begin Negotiations — opponent draws one, then you draw two",
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[
                Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(1)),
                Instruction::draw(2),
            ],
        },
    ]),
    ..CardRules::EMPTY
};

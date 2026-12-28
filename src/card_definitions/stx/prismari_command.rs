const PLAYER: TargetSpec = TargetSpec::one(TargetRule::Player {
    opponent_only: false,
});
const RECIPIENT: TargetSpec = TargetSpec::one(TargetRule::Any);
const ARTIFACT: TargetSpec = TargetSpec::one(object(16));
const DAMAGE: Instruction = Instruction::damage(2);
const DRAW: Instruction = Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2));
const DISCARD: Instruction = Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2));
const TREASURE: Instruction = Instruction::CreateTokens {
    players: PlayerSet::Targeted,
    token: Card::from_catalogue_id(5302),
    amount: AmountValue::Fixed(1),
    tapped: false,
};
const SECOND: Instruction = Instruction::SelectGroup(1);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Damage and exchange cards",
            targets: TargetPlan::Groups(&[RECIPIENT, PLAYER]),
            program: &[DAMAGE, SECOND, DRAW, DISCARD],
        },
        SpellMode {
            text: "Damage and create Treasure",
            targets: TargetPlan::Groups(&[RECIPIENT, PLAYER]),
            program: &[DAMAGE, SECOND, TREASURE],
        },
        SpellMode {
            text: "Damage and destroy an artifact",
            targets: TargetPlan::Groups(&[RECIPIENT, ARTIFACT]),
            program: &[DAMAGE, SECOND, Instruction::Destroy],
        },
        SpellMode {
            text: "Exchange cards and create Treasure",
            targets: TargetPlan::Groups(&[PLAYER, PLAYER]),
            program: &[DRAW, DISCARD, SECOND, TREASURE],
        },
        SpellMode {
            text: "Exchange cards and destroy an artifact",
            targets: TargetPlan::Groups(&[PLAYER, ARTIFACT]),
            program: &[DRAW, DISCARD, SECOND, Instruction::Destroy],
        },
        SpellMode {
            text: "Create Treasure and destroy an artifact",
            targets: TargetPlan::Groups(&[PLAYER, ARTIFACT]),
            program: &[TREASURE, SECOND, Instruction::Destroy],
        },
    ]),
    mode_counts: Some(&[2; 6]),
    ..CardRules::EMPTY
};

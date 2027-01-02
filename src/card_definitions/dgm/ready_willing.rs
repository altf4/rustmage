pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::ModifyThenUntap {
                    stats: Stats {
                        power: 0,
                        toughness: 0,
                    },
                    keywords: Keywords::INDESTRUCTIBLE,
                },
            ),
            Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            ),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(20044),
            Card::from_catalogue_id(20045),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

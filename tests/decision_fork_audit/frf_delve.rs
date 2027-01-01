use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 1)]);
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            has_delve: true,
            ..CardExtras::EMPTY
        },
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::DelvedCreatureKeywords(
                Keywords::FLYING,
            )],
        }],
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Hill Giant"])
        .top(&["Vampire Nighthawk"])
        .rules("Opt", &MILL)
        .rules("Hill Giant", &BODY)
        .start(audit);
    t.resolve("Opt");
    t.announce("Hill Giant");
    t.act(Action::BeginDelve);
    t.first(K::CastCosts);
    let object = t.game().object_ref(t.id("Vampire Nighthawk"));
    t.act(Action::ChooseDelver { object });
    t.pay();
    t.pass();
    assert_eq!(
        t.game().object_view(t.id("Hill Giant")).keywords,
        Keywords::FLYING
    );
}

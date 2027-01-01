use super::*;
#[path = "../support/bng_choice.rs"]
mod choices;

pub(super) fn exercise(audit: &mut Audit) {
    activation(audit);
    partition(audit);
}

fn activation(audit: &mut Audit) {
    let mut t = Deal::new(&["Hill Giant", "Bear Cub", "Grizzly Bears", "Shock"])
        .rules("Hill Giant", &choices::RETURN_X)
        .start(audit);
    t.resolve("Hill Giant");
    t.resolve("Bear Cub");
    t.resolve("Grizzly Bears");
    t.cast("Shock", Some(t.target("Bear Cub")));
    t.pass();
    t.main_phase(3);
    t.mana();
    t.announce_ability("Hill Giant", 0);
    t.reject(Action::ChooseX { value: 2 });
    t.act(Action::ChooseX { value: 1 });
    t.target_card("Bear Cub");
    t.finish_payment();
    assert_eq!(
        t.game().object_view(t.id("Grizzly Bears")).zone,
        Zone::Graveyard
    );
    t.pass();
    assert_eq!(
        t.game().object_view(t.id("Bear Cub")).zone,
        Zone::Battlefield
    );
}

fn partition(audit: &mut Audit) {
    const BEAR: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Shock", "Grizzly Bears"])
        .other(&["Bear Cub"])
        .rules("Shock", &choices::PARTITION)
        .rules("Grizzly Bears", &BEAR)
        .rules("Bear Cub", &BEAR)
        .start(audit);
    t.resolve("Shock");
    for (actor, name, pile) in [
        (P0, "Grizzly Bears", BattlefieldPile::Third),
        (P0, STARTER, BattlefieldPile::First),
        (P1, "Bear Cub", BattlefieldPile::Second),
    ] {
        assert_eq!(t.kind(), K::LinkedChoice);
        assert_eq!(t.game().actor(), Some(actor));
        let object = t.game().object_ref(t.id(name));
        t.reject(Action::ChooseBattlefieldPile { pile });
        t.act(Action::AssignBattlefieldPile { object, pile });
    }
    assert_eq!(t.kind(), K::Priority);
}

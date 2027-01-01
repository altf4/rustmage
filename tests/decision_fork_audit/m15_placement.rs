use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const CREATURE: CardRules = opener(2, 2);
    const SPELL: CardRules = spell(&[Instruction::OwnersPlaceAttackersInLibraries]);
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .rules("Grizzly Bears", &CREATURE)
        .rules("Bear Cub", &CREATURE)
        .rules("Opt", &SPELL)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    let attackers = [t.id("Grizzly Bears"), t.id("Bear Cub")];
    for card in attackers {
        t.act(Action::Attack { card });
    }
    t.act(Action::FinishAttackers);
    t.mana();
    t.resolve("Opt");
    for card in attackers {
        assert_eq!(t.kind(), K::TargetLibrary);
        t.act(Action::ChooseLibraryDestination {
            object: t.game().object_ref(card),
            destination: LibraryDestination::Top,
        });
    }
    assert_eq!(t.kind(), K::TargetLibrary);
    let first = attackers[1];
    assert!(t.game().observe(P1).target_library.is_none());
    let public = t.game().observe(P1).last_attacker_placements;
    assert_eq!(public.len(), 2);
    t.act(Action::ChooseLibraryDestination {
        object: t.game().object_ref(first),
        destination: LibraryDestination::Top,
    });
    assert_eq!(t.game().top_library_card(P0), Some(first));
    assert_eq!(t.game().observe(P1).last_attacker_placements, public);
}

use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OpponentCastsMatchingOwnGraveyardName {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
        },
        &[Instruction::LoseLife(
            PlayerSet::CastingPlayer,
            AmountValue::Fixed(10),
        )],
    )],
    ..CardRules::EMPTY
};

#[test]
fn matching_name_checks_the_actual_casters_graveyard_and_committed_spell_type() {
    let observer = Card::from_name("Shivan Dragon").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let caster = Player::P0;
    let opponent = caster.other();
    for (name, grave_owner, controller, loss) in [
        ("Bear Cub", caster, opponent, 10),
        ("Mu Yanling, Sky Dancer", caster, opponent, 10),
        ("Bear Cub", opponent, opponent, 0),
        ("Bear Cub", caster, caster, 0),
        ("Shock", caster, opponent, 0),
    ] {
        let mut game = scenario(caster);
        spawn(&mut game, controller, observer, Zone::Battlefield);
        put(&mut game, grave_owner, name, Zone::Graveyard);
        let spell = put(&mut game, caster, name, Zone::Hand);
        let target = (name == "Shock").then_some(Target::Player(opponent));
        cast(&mut game, spell, target);
        settle(&mut game);
        assert_eq!(game.state.players[caster.index()].life, 20 - loss, "{name}");
    }
}

#[test]
fn a_nameless_spell_and_a_spell_just_removed_from_its_own_graveyard_do_not_match() {
    let observer = Card::from_name("Shivan Dragon").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let caster = Player::P1;
    let opponent = caster.other();
    let mut game = scenario(caster);
    spawn(&mut game, opponent, observer, Zone::Battlefield);
    put(&mut game, caster, "Concealed Weapon", Zone::Graveyard);
    let disguised = put(&mut game, caster, "Concealed Weapon", Zone::Hand);
    act(&mut game, Action::AnnounceDisguise { card: disguised });
    pay(&mut game);
    assert!(
        game.observe(opponent).face_down_spells[0]
            .underlying
            .is_none()
    );
    settle(&mut game);
    assert_eq!(game.state.players[caster.index()].life, 20);

    let squee = put(&mut game, caster, "Squee, the Immortal", Zone::Graveyard);
    choose(&mut game, |action| match *action {
        Action::AnnounceCast { card } => card == squee,
        Action::AnnounceGraveyardFace { object, .. }
        | Action::AnnounceGraveyardPaid { object, .. } => object.card == squee,
        _ => false,
    });
    pay(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(squee));
    assert_eq!(game.state.players[caster.index()].life, 20);
}

#[test]
fn copying_the_trigger_and_removing_its_witness_leaves_the_original_caster_bound() {
    let observer = Card::from_name("Shivan Dragon").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &OBSERVER)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    game.state.players[caster.index()].life = 30;
    spawn(&mut game, opponent, observer, Zone::Battlefield);
    let witness = put(&mut game, caster, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, caster, "Bear Cub", Zone::Hand);
    cast(&mut game, spell, None);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::TriggeredAbility { ability: 0 });
    let target = Target::Stack(trigger.id);
    game.move_object(witness, Zone::Exile);

    let copy = put(&mut game, caster, "Return the Favor", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: copy });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(&mut game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[caster.index()].life, 10);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

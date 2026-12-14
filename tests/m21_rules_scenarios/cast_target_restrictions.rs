use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::TappedAsCastTarget,
    })),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Control,
        fragments: &[StaticAbilityFragment::ControlAttached],
    }],
    ..CardRules::EMPTY
};

const RETARGET: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::ChangeSingleStackTarget],
    ),
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn cast_only_tapped_restriction_does_not_invalidate_a_target_on_resolution() {
    let player = Player::P0;
    let aura = Card::from_name("Coerced to Kill").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    let mut game = scenario(player);
    let bear = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    let giant = spawn(
        &mut game,
        player.other(),
        Card::HillGiant,
        Zone::Battlefield,
    );
    let land = spawn(&mut game, player.other(), Card::Forest, Zone::Battlefield);
    let spell = spawn(&mut game, player, aura, Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());

    game.state.objects[bear as usize].tapped = true;
    game.state.objects[land as usize].tapped = true;
    act(&mut game, announce);
    let pick = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut game, pick(giant));
    reject(&mut game, pick(land));
    let checkpoint = game.snapshot();
    let action = pick(bear);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    game.state.objects[bear as usize].tapped = false;
    settle(&mut game);
    assert_eq!(
        game.object_view(spell).attached_to,
        Some(game.object_ref(bear))
    );
    assert_eq!(game.object_view(bear).controller, player);
}

#[test]
fn changing_original_or_copied_aura_targets_allows_an_untapped_creature() {
    let player = Player::P0;
    let aura = Card::from_name("Coerced to Kill").unwrap();
    let instant = Card::from_name("Opt").unwrap();
    for (operation, copied) in [(&RETARGET, false), (&COPY, true)] {
        let _rules = fixture_rules::activate(&[(aura, &AURA), (instant, operation)]);
        let mut game = scenario(player);
        let first = spawn(
            &mut game,
            player.other(),
            Card::GrizzlyBears,
            Zone::Battlefield,
        );
        let second = spawn(
            &mut game,
            player.other(),
            Card::HillGiant,
            Zone::Battlefield,
        );
        let tapped_land = spawn(&mut game, player.other(), Card::Forest, Zone::Battlefield);
        let spell = spawn(&mut game, player, aura, Zone::Hand);
        let effect = spawn(&mut game, player, instant, Zone::Hand);
        game.state.objects[first as usize].tapped = true;
        game.state.objects[tapped_land as usize].tapped = true;
        cast(&mut game, spell, Some(Target::Card(first)));
        cast(&mut game, effect, Some(Target::Spell(spell)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.observe(player).retarget.unwrap().item.is_copy, copied);
        reject(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(tapped_land),
            },
        );
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(second),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        settle(&mut game);
        assert_eq!(game.object_view(second).controller, player);
        assert_eq!(game.object_view(first).controller == player, copied);
    }
}

#[test]
fn direct_aura_entry_can_attach_to_an_untapped_creature() {
    let player = Player::P0;
    let aura = Card::from_name("Coerced to Kill").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    let mut game = scenario(player);
    let bear = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    spawn(
        &mut game,
        player.other(),
        Card::HillGiant,
        Zone::Battlefield,
    );
    let land = spawn(&mut game, player.other(), Card::Forest, Zone::Battlefield);
    let card = spawn(&mut game, player, aura, Zone::Graveyard);
    let movement = game.entry_move(card, Zone::Battlefield, false);
    game.stage_entries(vec![movement], None);
    game.advance_entries();
    let land = game.object_ref(land);
    let bear = game.object_ref(bear);
    reject(&mut game, Action::ChooseAuraAttachment { object: land });
    act(&mut game, Action::ChooseAuraAttachment { object: bear });
    assert_eq!(game.object_view(card).attached_to, Some(bear));
    assert_eq!(game.object_view(bear.card).controller, player);
}
